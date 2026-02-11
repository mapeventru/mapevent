use crate::repositories::seaorm::entity::event_categories;
use crate::repositories::seaorm::entity::event_categories::ActiveModel as EventCategoryActiveModel;
use crate::repositories::seaorm::entity::event_categories::Entity as EventCategories;
use crate::repositories::seaorm::entity::event_categories::Model as EventCategoryModel;
use crate::repositories::seaorm::entity::events;
use crate::repositories::seaorm::entity::events::ActiveModel as EventActiveModel;
use crate::repositories::seaorm::entity::events::Entity as Events;
use crate::repositories::seaorm::entity::locations;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::entities::coordinates::Coordinates;
use domain::entities::coordinates::Latitude;
use domain::entities::coordinates::Longitude;
use domain::entities::event::EventStatus;
use domain::entities::identifiers::{CategoryID, EventID, LocationID, OrganizerID, UserID};
use domain::errors::ErrorHandlingUtils;
use domain::repositories::event_repository::EventRepository;
use domain::repositories::location_repository::LocationRepository;
use log::trace;
use sea_orm::prelude::*;
use sea_orm::ActiveValue::Set;
use sea_orm::DbBackend;
use sea_orm::FromQueryResult;
use sea_orm::JoinType;
use sea_orm::QueryOrder;
use sea_orm::QuerySelect;
use sea_orm::Statement;
use sea_orm::TransactionTrait;
use sea_orm::{Condition, QueryFilter};
use sea_orm::{DatabaseConnection, EntityTrait};
use std::collections::HashSet;
use std::error::Error;

mod specification {
    use domain::entities::event::{Event, EventFilterSanitized};
    pub type SpecEvent = Event<i32>;
    pub type SpecEventFilterSanitized = EventFilterSanitized<i32>;
    use domain::dto::commands::event::EventCreationData;
    pub type SpecEventCreationData = EventCreationData<i32>;
}

use specification::SpecEvent as Event;
use specification::SpecEventCreationData as EventCreationData;
use specification::SpecEventFilterSanitized as EventFilterSanitized;

#[derive(Debug, Clone)]
pub struct SeaormEventRepository {
    db: DatabaseConnection,
}

impl SeaormEventRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    #[allow(dead_code)]
    pub async fn check_if_near_location(
        target_coordinates: Coordinates,
        distance_km: f64,
        location_repository: &impl LocationRepository<i32>,
        current_location_id: LocationID<i32>,
    ) -> bool {
        match location_repository.find_by_id(current_location_id).await {
            Ok(found_result) => match found_result {
                Some(location) => {
                    let event_coordinates = location.get_coordinates();
                    trace!("user coordinates: {:?}", target_coordinates);
                    trace!("event coordinates: {:?}", event_coordinates);
                    trace!("distance_km: {:?}", distance_km);
                    let res = event_coordinates.in_distance(&target_coordinates, distance_km);
                    trace!("check_if_near: {:?}", res);
                    res
                }
                None => false,
            },
            Err(_) => false,
        }
    }

    async fn build_search_conditions(
        &self,
        filter: &EventFilterSanitized,
    ) -> Result<Condition, Box<dyn Error + Send + Sync>> {
        let mut condition = Condition::all();

        condition = condition.add(events::Column::StatusId.eq(1));
        condition = self.add_datetime_condition(condition, filter).await?;
        condition = self.add_category_condition(condition, filter).await?;
        condition = self.add_location_condition(condition, filter).await?;
        condition = self.add_distance_condition(condition, filter).await?;

        Ok(condition)
    }

    async fn add_datetime_condition(
        &self,
        mut condition: Condition,
        filter: &EventFilterSanitized,
    ) -> Result<Condition, Box<dyn Error + Send + Sync>> {
        if let Some(datetime_filter) = &filter.datetime_filter {
            condition = condition
                .add(events::Column::StartDatetime.lte(datetime_filter.start_datetime))
                .add(events::Column::EndDatetime.gt(datetime_filter.end_datetime));
        } else {
            let now = Utc::now();
            condition = condition
                .add(events::Column::StartDatetime.lte(now))
                .add(events::Column::EndDatetime.gt(now));
        }
        Ok(condition)
    }

    async fn add_category_condition(
        &self,
        mut condition: Condition,
        filter: &EventFilterSanitized,
    ) -> Result<Condition, Box<dyn Error + Send + Sync>> {
        if let Some(category_filter) = &filter.category_filter {
            condition = condition.add(
                event_categories::Column::CategoryId
                    .is_in(category_filter.category_ids.iter().map(|id| *id.inner())),
            );
        }
        Ok(condition)
    }

    async fn add_location_condition(
        &self,
        mut condition: Condition,
        filter: &EventFilterSanitized,
    ) -> Result<Condition, Box<dyn Error + Send + Sync>> {
        if let Some(location_filter) = &filter.location_filter {
            condition = condition
                .add(events::Column::LocationId.eq(*location_filter.target_location_id.inner()));
        }
        Ok(condition)
    }

    async fn add_distance_condition(
        &self,
        mut condition: Condition,
        filter: &EventFilterSanitized,
    ) -> Result<Condition, Box<dyn Error + Send + Sync>> {
        let target_coordinates = filter.coordinate_filter.get_target_coordinates();
        let max_distance_km = filter.coordinate_filter.get_distance_km();

        let raw_sql = format!(
            "ST_DWithin(location::geography, ST_MakePoint({}, {})::geography, {})",
            target_coordinates.get_longitude().0,
            target_coordinates.get_latitude().0,
            max_distance_km * 1000.0
        );

        condition = condition.add(Expr::cust(raw_sql));
        Ok(condition)
    }

    async fn build_query_with_conditions(
        &self,
        filter: &EventFilterSanitized,
        condition: Condition,
    ) -> Result<(Select<Events>, u64), Box<dyn Error + Send + Sync>> {
        let offset = filter.pagination.get_offset();
        let limit = filter.pagination.get_page_size();

        let mut query = Events::find()
            .column_as(Expr::cust("location::text"), "location")
            .column_as(Expr::cust("COUNT(*) OVER()"), "total_count")
            .filter(condition)
            .join(JoinType::InnerJoin, locations::Relation::Events.def().rev())
            .offset(offset)
            .limit(limit);

        query = self.add_category_joins_and_grouping(query, filter).await?;
        query = self.add_distance_ordering(query, filter).await?;

        Ok((query, limit))
    }

    async fn add_category_joins_and_grouping(
        &self,
        mut query: Select<Events>,
        filter: &EventFilterSanitized,
    ) -> Result<Select<Events>, Box<dyn Error + Send + Sync>> {
        if let Some(category_filter) = &filter.category_filter {
            query = query
                .join(
                    sea_orm::JoinType::InnerJoin,
                    event_categories::Relation::Events.def().rev(),
                )
                .group_by(events::Column::Id)
                .having(
                    event_categories::Column::CategoryId
                        .count()
                        .eq(category_filter.category_ids.len() as i32),
                );
        }
        Ok(query)
    }

    async fn add_distance_ordering(
        &self,
        mut query: Select<Events>,
        filter: &EventFilterSanitized,
    ) -> Result<Select<Events>, Box<dyn Error + Send + Sync>> {
        let target_coordinates = filter.coordinate_filter.get_target_coordinates();

        query = query.order_by_asc(Expr::cust(format!(
            "ST_Distance(location::geography, ST_MakePoint({}, {})::geography)",
            target_coordinates.get_longitude().0,
            target_coordinates.get_latitude().0,
        )));

        Ok(query)
    }

    fn calculate_last_page_number(
        &self,
        db_events_with_count: &[EventWithCount],
        limit: u64,
    ) -> u64 {
        if db_events_with_count.is_empty() {
            return 0;
        }

        let total_count = db_events_with_count[0].total_count as u64;
        if total_count == 0 {
            return 0;
        }

        (total_count as f64 / limit as f64).ceil() as u64
    }

    async fn convert_db_events_to_domain(
        &self,
        db_events_with_count: Vec<EventWithCount>,
    ) -> Result<Vec<Event>, Box<dyn Error + Send + Sync>> {
        let mut events = Vec::with_capacity(db_events_with_count.len());

        for db_event in db_events_with_count {
            let event = self.convert_single_db_event(db_event).await?;
            events.push(event);
        }

        Ok(events)
    }

    async fn convert_single_db_event(
        &self,
        db_event: EventWithCount,
    ) -> Result<Event, Box<dyn Error + Send + Sync>> {
        let categories = self.fetch_event_categories(db_event.id).await?;
        let category_ids = self.extract_category_ids(&categories);
        let coordinates = self.build_coordinates(db_event.latitude, db_event.longitude)?;
        let db_event_id = db_event.id;
        let db_event_user_id = db_event.user_id;
        let event_data = self.build_event_creation_data(db_event, category_ids, coordinates)?;

        let event = Event::new(
            EventID::<i32>::new(db_event_id),
            event_data,
            UserID::<i32>::new(db_event_user_id),
        );

        Ok(event)
    }

    async fn fetch_event_categories(
        &self,
        event_id: i32,
    ) -> Result<Vec<EventCategoryModel>, Box<dyn Error + Send + Sync>> {
        EventCategories::find()
            .filter(Condition::all().add(event_categories::Column::EventId.eq(event_id)))
            .all(&self.db)
            .await
            .map_err(Into::into)
    }

    fn extract_category_ids(&self, categories: &[EventCategoryModel]) -> HashSet<CategoryID<i32>> {
        categories
            .iter()
            .map(|c| CategoryID::new(c.category_id))
            .collect()
    }

    fn build_coordinates(
        &self,
        latitude: f64,
        longitude: f64,
    ) -> Result<Coordinates, Box<dyn Error + Send + Sync>> {
        let latitude = Latitude::new(latitude)?;
        let longitude = Longitude::new(longitude)?;
        Ok(Coordinates::new(latitude, longitude))
    }

    fn build_event_creation_data(
        &self,
        db_event: EventWithCount,
        category_ids: HashSet<CategoryID<i32>>,
        coordinates: Coordinates,
    ) -> Result<EventCreationData, Box<dyn Error + Send + Sync>> {
        EventCreationData::new(
            db_event.title,
            db_event.description,
            LocationID::<i32>::new(db_event.location_id),
            OrganizerID::<i32>::new(db_event.organizer_id),
            category_ids,
            coordinates,
            db_event.start_datetime.to_utc(),
            db_event.end_datetime.to_utc(),
            db_event.image_path,
        )
        .map_err(Into::into)
    }
}

#[async_trait]
impl EventRepository<i32> for SeaormEventRepository {
    async fn find_by_id(
        &self,
        id: EventID<i32>,
    ) -> Result<Option<Event>, Box<dyn Error + Send + Sync>> {
        let find_result: Option<events::Model> = Events::find_by_id(*id.inner())
            .column_as(Expr::cust("location::text"), "location")
            .one(&self.db)
            .await?;
        if let Some(db_event) = find_result {
            let categories = EventCategories::find()
                .filter(Condition::all().add(event_categories::Column::EventId.eq(*id.inner())))
                .all(&self.db)
                .await?;
            let category_ids = categories
                .iter()
                .map(|c| CategoryID::new(c.category_id))
                .collect::<HashSet<CategoryID<i32>>>();
            let latitude = Latitude::new(db_event.latitude)?;
            let longitude = Longitude::new(db_event.longitude)?;
            let coordinates = Coordinates::new(latitude, longitude);
            let data = EventCreationData::new(
                db_event.title,
                db_event.description,
                LocationID::<i32>::new(db_event.location_id),
                OrganizerID::<i32>::new(db_event.organizer_id),
                category_ids,
                coordinates,
                db_event.start_datetime.to_utc(),
                db_event.end_datetime.to_utc(),
                db_event.image_path,
            )?;
            let mut event = Event::new(
                EventID::<i32>::new(db_event.id),
                data,
                UserID::<i32>::new(db_event.user_id),
            );
            event.set_status(EventStatus::from_int(db_event.status_id)?);
            return Ok(Some(event));
        }
        Ok(None)
    }

    async fn find_all(&self) -> Result<Vec<Event>, Box<dyn Error + Send + Sync>> {
        let db_events: Vec<events::Model> = Events::find()
            .column_as(Expr::cust("location::text"), "location")
            .all(&self.db)
            .await?;
        let mut events = Vec::<Event>::new();
        for db_event in db_events {
            let categories = EventCategories::find()
                .filter(Condition::all().add(event_categories::Column::EventId.eq(db_event.id)))
                .all(&self.db)
                .await?;
            let category_ids = categories
                .iter()
                .map(|c| CategoryID::new(c.category_id))
                .collect::<HashSet<CategoryID<i32>>>();
            let latitude = Latitude::new(db_event.latitude)?;
            let longitude = Longitude::new(db_event.longitude)?;
            let coordinates = Coordinates::new(latitude, longitude);
            let data = EventCreationData::new(
                db_event.title,
                db_event.description,
                LocationID::<i32>::new(db_event.location_id),
                OrganizerID::<i32>::new(db_event.organizer_id),
                category_ids,
                coordinates,
                db_event.start_datetime.to_utc(),
                db_event.end_datetime.to_utc(),
                db_event.image_path,
            )?;
            let event = Event::new(
                EventID::<i32>::new(db_event.id),
                data,
                UserID::<i32>::new(db_event.user_id),
            );
            events.push(event);
        }
        return Ok(events);
    }

    async fn create(
        &self,
        event_creation_data: EventCreationData,
        user_id: UserID<i32>,
    ) -> Result<EventID<i32>, Box<dyn Error + Send + Sync>> {
        let stmt = Statement::from_sql_and_values(
            DbBackend::Postgres,
            r#"
            INSERT INTO events (location_id, organizer_id, user_id, status_id, latitude, longitude, title, description, start_datetime, end_datetime, image_path)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            RETURNING id
            "#,
            vec![
                (*event_creation_data.location_id.inner()).into(),
                (*event_creation_data.organizer_id.inner()).into(),
                (*user_id.inner()).into(),
                event_creation_data.status.to_int().into(),
                event_creation_data.coordinates.get_latitude().0.into(),
                event_creation_data.coordinates.get_longitude().0.into(),
                event_creation_data.title.into(),
                event_creation_data.description.into(),
                event_creation_data.start_datetime.fixed_offset().into(),
                event_creation_data.end_datetime.fixed_offset().into(),
                event_creation_data.image_path.into(),
            ],
        );

        let transaction = self.db.begin().await?;
        let creation_result = transaction.query_one(stmt).await?;
        match creation_result {
            Some(result) => {
                let created_event_id = result.try_get_by_index::<i32>(0)?;

                for category_id in event_creation_data.category_ids.iter() {
                    let event_category_active_model = EventCategoryActiveModel {
                        event_id: Set(created_event_id),
                        category_id: Set(*category_id.inner()),
                        ..Default::default()
                    };
                    event_category_active_model.insert(&transaction).await?;
                }
                transaction.commit().await?;
                Ok(created_event_id.into())
            }
            None => Err(Box::new(ErrorHandlingUtils::application_error(
                "event creation error",
                None,
            ))),
        }
    }

    async fn update<'a>(
        &self,
        event: &'a Event,
    ) -> Result<EventID<i32>, Box<dyn Error + Send + Sync>> {
        let transaction = self.db.begin().await?;
        let new_event_active_model = EventActiveModel {
            id: Set(*event.get_id().inner()),
            location_id: Set(*event.get_location_id().inner()),
            organizer_id: Set(*event.get_organizer_id().inner()),
            user_id: Set(*event.get_user_id().inner()),
            status_id: Set(event.get_status().to_int()),
            latitude: Set(event.get_coordinates().get_latitude().0),
            longitude: Set(event.get_coordinates().get_longitude().0),
            title: Set(event.get_title().to_owned()),
            description: Set(event.get_description().to_owned()),
            start_datetime: Set(event.get_start_datetime().fixed_offset()),
            end_datetime: Set(event.get_end_datetime().fixed_offset()),
            image_path: Set(event.get_image_path().to_owned()),
        };
        let updated_event = new_event_active_model.update(&transaction).await?;
        EventCategories::delete_many()
            .filter(event_categories::Column::EventId.eq(updated_event.id))
            .exec(&transaction)
            .await?;
        let new_db_event_categories = event
            .get_category_ids()
            .iter()
            .map(|category_id| EventCategoryActiveModel {
                event_id: Set(updated_event.id),
                category_id: Set(*category_id.inner()),
                ..Default::default()
            })
            .collect::<Vec<_>>();
        EventCategories::insert_many(new_db_event_categories)
            .exec(&transaction)
            .await?;
        transaction.commit().await?;
        Ok(updated_event.id.into())
    }

    async fn delete(
        &self,
        event_id: EventID<i32>,
    ) -> Result<EventID<i32>, Box<dyn Error + Send + Sync>> {
        let transaction = self.db.begin().await?;
        EventCategories::delete_many()
            .filter(event_categories::Column::EventId.eq(*event_id.inner()))
            .exec(&transaction)
            .await?;
        Events::delete_by_id(*event_id.inner())
            .exec(&transaction)
            .await?;
        transaction.commit().await?;
        Ok(event_id)
    }

    async fn find_by_location_id(
        &self,
        location_id: LocationID<i32>,
    ) -> Result<Vec<Event>, Box<dyn Error + Send + Sync>> {
        let db_events: Vec<events::Model> = Events::find()
            .column_as(Expr::cust("location::text"), "location")
            .filter(events::Column::LocationId.eq(*location_id.inner()))
            .all(&self.db)
            .await?;
        let mut events = Vec::<Event>::new();
        for db_event in db_events {
            let categories = EventCategories::find()
                .filter(event_categories::Column::EventId.eq(db_event.id))
                .all(&self.db)
                .await?;
            let category_ids = categories
                .iter()
                .map(|c| CategoryID::new(c.category_id))
                .collect::<HashSet<CategoryID<i32>>>();
            let latitude = Latitude::new(db_event.latitude)?;
            let longitude = Longitude::new(db_event.longitude)?;
            let coordinates = Coordinates::new(latitude, longitude);
            let data = EventCreationData::new(
                db_event.title,
                db_event.description,
                LocationID::<i32>::new(db_event.location_id),
                OrganizerID::<i32>::new(db_event.organizer_id),
                category_ids,
                coordinates,
                db_event.start_datetime.to_utc(),
                db_event.end_datetime.to_utc(),
                db_event.image_path,
            )?;
            let event = Event::new(
                EventID::<i32>::new(db_event.id),
                data,
                UserID::<i32>::new(db_event.user_id),
            );
            events.push(event);
        }
        return Ok(events);
    }

    async fn find_by_organizer_id(
        &self,
        organizer_id: OrganizerID<i32>,
    ) -> Result<Vec<Event>, Box<dyn Error + Send + Sync>> {
        let db_events: Vec<events::Model> = Events::find()
            .column_as(Expr::cust("location::text"), "location")
            .filter(events::Column::OrganizerId.eq(*organizer_id.inner()))
            .all(&self.db)
            .await?;
        let mut events = Vec::<Event>::new();
        for db_event in db_events {
            let categories = EventCategories::find()
                .filter(event_categories::Column::EventId.eq(db_event.id))
                .all(&self.db)
                .await?;
            let category_ids = categories
                .iter()
                .map(|c| CategoryID::new(c.category_id))
                .collect::<HashSet<CategoryID<i32>>>();
            let latitude = Latitude::new(db_event.latitude)?;
            let longitude = Longitude::new(db_event.longitude)?;
            let coordinates = Coordinates::new(latitude, longitude);
            let data = EventCreationData::new(
                db_event.title,
                db_event.description,
                LocationID::<i32>::new(db_event.location_id),
                OrganizerID::<i32>::new(db_event.organizer_id),
                category_ids,
                coordinates,
                db_event.start_datetime.to_utc(),
                db_event.end_datetime.to_utc(),
                db_event.image_path,
            )?;
            let event = Event::new(
                EventID::<i32>::new(db_event.id),
                data,
                UserID::<i32>::new(db_event.user_id),
            );
            events.push(event);
        }
        return Ok(events);
    }

    async fn search_events<'a>(
        &self,
        filter: &'a EventFilterSanitized,
    ) -> Result<(Vec<Event>, u64), Box<dyn Error + Send + Sync>> {
        let condition = self.build_search_conditions(filter).await?;
        let (query, limit) = self.build_query_with_conditions(filter, condition).await?;
        let db_events_with_count = query.into_model::<EventWithCount>().all(&self.db).await?;
        let last_page_number = self.calculate_last_page_number(&db_events_with_count, limit);
        let events = self
            .convert_db_events_to_domain(db_events_with_count)
            .await?;

        Ok((events, last_page_number))
    }

    // async fn search_events<'a>(
    //     &self,
    //     filter: &'a EventFilterSanitized,
    // ) -> Result<(Vec<Event>, u64), Box<dyn Error + Send + Sync>> {
    //     let mut condition = Condition::all();
    //     condition = condition.add(events::Column::StatusId.eq(1));
    //     if let Some(datetime_filter) = &filter.datetime_filter {
    //         condition = condition
    //             .add(events::Column::StartDatetime.lte(datetime_filter.start_datetime))
    //             .add(events::Column::EndDatetime.gt(datetime_filter.end_datetime));
    //     } else {
    //         let now = Utc::now();
    //         condition = condition
    //             .add(events::Column::StartDatetime.lte(now))
    //             .add(events::Column::EndDatetime.gt(now));
    //     }
    //     if let Some(category_filter) = &filter.category_filter {
    //         condition = condition.add(
    //             event_categories::Column::CategoryId
    //                 .is_in(category_filter.category_ids.iter().map(|id| *id.inner())),
    //         );
    //     }
    //     if let Some(location_filter) = &filter.location_filter {
    //         condition = condition
    //             .add(events::Column::LocationId.eq(*location_filter.target_location_id.inner()));
    //     }
    //     let target_coordinates = filter.coordinate_filter.get_target_coordinates();
    //     let max_distance_km = filter.coordinate_filter.get_distance_km();
    //     let raw_sql = format!(
    //         "ST_DWithin(location::geography, ST_MakePoint({}, {})::geography, {})",
    //         target_coordinates.get_longitude().0,
    //         target_coordinates.get_latitude().0,
    //         max_distance_km * 1000.0
    //     );
    //     condition = condition.add(Expr::cust(raw_sql));

    //     let offset = filter.pagination.get_offset();
    //     let limit = filter.pagination.get_page_size();

    //     let mut query = Events::find()
    //         .column_as(Expr::cust("location::text"), "location")
    //         .column_as(Expr::cust("COUNT(*) OVER()"), "total_count")
    //         .filter(condition)
    //         .join(JoinType::InnerJoin, locations::Relation::Events.def().rev())
    //         .offset(offset)
    //         .limit(limit);
    //     if let Some(category_filter) = &filter.category_filter {
    //         query = query
    //             .join(
    //                 sea_orm::JoinType::InnerJoin,
    //                 event_categories::Relation::Events.def().rev(),
    //             )
    //             .group_by(events::Column::Id)
    //             .having(
    //                 event_categories::Column::CategoryId
    //                     .count()
    //                     .eq(category_filter.category_ids.len() as i32),
    //             );
    //     }

    //     query = query.order_by_asc(Expr::cust(format!(
    //         // "ST_Distance(location, ST_GeomFromText('POINT({} {})', 4326))",
    //         "ST_Distance(location::geography, ST_MakePoint({}, {})::geography)",
    //         target_coordinates.get_longitude().0,
    //         target_coordinates.get_latitude().0,
    //     )));

    //     let db_events_with_count: Vec<EventWithCount> =
    //         query.into_model::<EventWithCount>().all(&self.db).await?;

    //     let last_page_number = if db_events_with_count.is_empty() {
    //         0
    //     } else {
    //         let total_count = db_events_with_count[0].total_count as u64;
    //         if total_count == 0 {
    //             0
    //         } else {
    //             (total_count as f64 / limit as f64).ceil() as u64
    //         }
    //     };

    //     let mut events = vec![];
    //     for db_event in db_events_with_count {
    //         let categories = EventCategories::find()
    //             .filter(Condition::all().add(event_categories::Column::EventId.eq(db_event.id)))
    //             .all(&self.db)
    //             .await?;
    //         let category_ids = categories
    //             .iter()
    //             .map(|c| CategoryID::new(c.category_id))
    //             .collect::<HashSet<CategoryID<i32>>>();
    //         let latitude = Latitude::new(db_event.latitude)?;
    //         let longitude = Longitude::new(db_event.longitude)?;
    //         let coordinates = Coordinates::new(latitude, longitude);
    //         let data = EventCreationData::new(
    //             db_event.title,
    //             db_event.description,
    //             LocationID::<i32>::new(db_event.location_id),
    //             OrganizerID::<i32>::new(db_event.organizer_id),
    //             category_ids,
    //             coordinates,
    //             db_event.start_datetime.to_utc(),
    //             db_event.end_datetime.to_utc(),
    //             db_event.image_path,
    //         )?;
    //         let event = Event::new(
    //             EventID::<i32>::new(db_event.id),
    //             data,
    //             UserID::<i32>::new(db_event.user_id),
    //         );
    //         events.push(event);
    //     }
    //     Ok((events, last_page_number))
    // }

    async fn withdraw_event(
        &self,
        id: EventID<i32>,
    ) -> Result<EventID<i32>, Box<dyn Error + Send + Sync>> {
        let stmt = Statement::from_sql_and_values(
            DbBackend::Postgres,
            r#"
            UPDATE events
            SET status_id = 0
            WHERE id = $1
            "#,
            vec![(*id.inner()).into()],
        );
        self.db.query_one(stmt).await?;
        Ok(id)
    }

    async fn publish_event(
        &self,
        id: EventID<i32>,
    ) -> Result<EventID<i32>, Box<dyn Error + Send + Sync>> {
        let stmt = Statement::from_sql_and_values(
            DbBackend::Postgres,
            r#"
            UPDATE events
            SET status_id = 1
            WHERE id = $1
            "#,
            vec![(*id.inner()).into()],
        );
        self.db.query_one(stmt).await?;
        Ok(id)
    }

    async fn get_last_page_number(
        &self,
        page_size: u64,
    ) -> Result<u64, Box<dyn Error + Send + Sync>> {
        let count = Events::find().count(&self.db).await?;
        let max_page = count / page_size;
        Ok(max_page)
    }
}

pub async fn get_search_path(db: &DatabaseConnection) -> Result<String, DbErr> {
    let result: Option<String> = db
        .query_one(sea_orm::Statement::from_string(
            db.get_database_backend(),
            "SHOW search_path".to_string(),
        ))
        .await?
        .and_then(|row| row.try_get("", "search_path").ok());

    Ok(result.unwrap_or_else(|| "unknown".to_string()))
}

#[derive(Debug, FromQueryResult)]
struct EventWithCount {
    #[sea_orm(from_col = "id")]
    id: i32,
    #[sea_orm(from_col = "title")]
    title: String,
    #[sea_orm(from_col = "description")]
    description: String,
    #[sea_orm(from_col = "user_id")]
    user_id: i32,
    #[sea_orm(from_col = "location_id")]
    location_id: i32,
    #[sea_orm(from_col = "organizer_id")]
    organizer_id: i32,
    #[sea_orm(from_col = "latitude")]
    latitude: f64,
    #[sea_orm(from_col = "longitude")]
    longitude: f64,
    #[sea_orm(from_col = "start_datetime")]
    start_datetime: DateTime<Utc>,
    #[sea_orm(from_col = "end_datetime")]
    end_datetime: DateTime<Utc>,
    #[sea_orm(from_col = "image_path")]
    image_path: String,
    #[sea_orm(from_col = "total_count")]
    total_count: i64,
}
