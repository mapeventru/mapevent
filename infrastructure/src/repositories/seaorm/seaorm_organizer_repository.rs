use crate::repositories::seaorm::entity::organizers;
use crate::repositories::seaorm::entity::organizers::ActiveModel as OrganizerActiveModel;
use crate::repositories::seaorm::entity::organizers::Entity as Organizers;
use async_trait::async_trait;
use domain::dto::commands::organizer::OrganizerCreationData;
use domain::entities::email::Email;
use domain::entities::identifiers::OrganizerID;
use domain::entities::organizer::OrganizerName;
use domain::entities::pagination::PaginationRequestSanitized;
use domain::entities::phone::Phone;
use domain::entities::tg_account::TgAccount;
use domain::errors::ErrorHandlingUtils;
use domain::repositories::organizer_repository::OrganizerRepository;
use sea_orm::prelude::*;
use sea_orm::sea_query::Func;
use sea_orm::ActiveValue::Set;
use sea_orm::QueryFilter;
use sea_orm::QuerySelect;
use sea_orm::{DatabaseConnection, EntityTrait};
use std::error::Error;

mod specification {
    use domain::entities::organizer::Organizer;
    pub type SpecOrganizer = Organizer<i32>;
}

use specification::SpecOrganizer as Organizer;

#[derive(Debug, Clone)]
pub struct SeaormOrganizerRepository {
    db: DatabaseConnection,
}

impl SeaormOrganizerRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl OrganizerRepository<i32> for SeaormOrganizerRepository {
    async fn find_by_id(
        &self,
        id: OrganizerID<i32>,
    ) -> Result<Option<Organizer>, Box<dyn Error + Send + Sync>> {
        let find_result: Option<organizers::Model> =
            Organizers::find_by_id(*id.inner()).one(&self.db).await?;
        if let Some(db_organizer) = find_result {
            let name = OrganizerName::new(&db_organizer.name).map_err(|e| {
                ErrorHandlingUtils::invalid_request_data_format(&e.to_string(), Some(Box::new(e)))
            })?;
            let email = db_organizer
                .email
                .map(|e| {
                    Email::new(&e).map_err(|e| {
                        ErrorHandlingUtils::invalid_request_data_format(
                            &e.to_string(),
                            Some(Box::new(e)),
                        )
                    })
                })
                .transpose()?;
            let phone = db_organizer
                .phone
                .map(|e| {
                    Phone::new(&e).map_err(|e| {
                        ErrorHandlingUtils::invalid_request_data_format(
                            &e.to_string(),
                            Some(Box::new(e)),
                        )
                    })
                })
                .transpose()?;
            let tg_account = db_organizer
                .tg_account
                .map(|e| {
                    TgAccount::new(&e).map_err(|e| {
                        ErrorHandlingUtils::invalid_request_data_format(
                            &e.to_string(),
                            Some(Box::new(e)),
                        )
                    })
                })
                .transpose()?;
            let organizer = Organizer::new(
                OrganizerID::<i32>::new(db_organizer.id),
                name,
                email,
                phone,
                tg_account,
            );
            return Ok(Some(organizer));
        }
        Ok(None)
    }

    async fn find_all(&self) -> Result<Vec<Organizer>, Box<dyn Error + Send + Sync>> {
        let db_organizers: Vec<organizers::Model> = Organizers::find().all(&self.db).await?;
        let mut organizers = Vec::<Organizer>::new();
        for db_organizer in db_organizers {
            let name = OrganizerName::new(&db_organizer.name).map_err(|e| {
                ErrorHandlingUtils::invalid_request_data_format(&e.to_string(), Some(Box::new(e)))
            })?;
            let email = db_organizer
                .email
                .map(|e| {
                    Email::new(&e).map_err(|e| {
                        ErrorHandlingUtils::invalid_request_data_format(
                            &e.to_string(),
                            Some(Box::new(e)),
                        )
                    })
                })
                .transpose()?;
            let phone = db_organizer
                .phone
                .map(|e| {
                    Phone::new(&e).map_err(|e| {
                        ErrorHandlingUtils::invalid_request_data_format(
                            &e.to_string(),
                            Some(Box::new(e)),
                        )
                    })
                })
                .transpose()?;
            let tg_account = db_organizer
                .tg_account
                .map(|e| {
                    TgAccount::new(&e).map_err(|e| {
                        ErrorHandlingUtils::invalid_request_data_format(
                            &e.to_string(),
                            Some(Box::new(e)),
                        )
                    })
                })
                .transpose()?;
            let organizer = Organizer::new(
                OrganizerID::<i32>::new(db_organizer.id),
                name,
                email,
                phone,
                tg_account,
            );
            organizers.push(organizer);
        }
        return Ok(organizers);
    }

    async fn create(
        &self,
        organizer_creation_data: OrganizerCreationData,
    ) -> Result<OrganizerID<i32>, Box<dyn Error + Send + Sync>> {
        let new_organizer_active_model = OrganizerActiveModel {
            name: Set(organizer_creation_data.name.0),
            email: Set(organizer_creation_data.email.map(|e| e.0)),
            phone: Set(organizer_creation_data.phone.map(|p| p.0)),
            tg_account: Set(organizer_creation_data.tg_account.map(|t| t.0)),
            ..Default::default()
        };
        let created_organizer = new_organizer_active_model.insert(&self.db).await?;
        Ok(created_organizer.id.into())
    }

    async fn update<'a>(
        &self,
        organizer: &'a Organizer,
    ) -> Result<OrganizerID<i32>, Box<dyn Error + Send + Sync>> {
        let new_organizer_active_model = OrganizerActiveModel {
            id: Set(*organizer.get_id().inner()),
            name: Set(organizer.get_name().0.clone()),
            email: Set(organizer.get_email().map(|e| e.0.clone())),
            phone: Set(organizer.get_phone().map(|p| p.0.clone())),
            tg_account: Set(organizer.get_tg_account().map(|t| t.0.clone())),
        };
        let updated_organizer = new_organizer_active_model.update(&self.db).await?;
        Ok(updated_organizer.id.into())
    }

    async fn delete(
        &self,
        organizer_id: OrganizerID<i32>,
    ) -> Result<OrganizerID<i32>, Box<dyn Error + Send + Sync>> {
        Organizers::delete_by_id(*organizer_id.inner())
            .exec(&self.db)
            .await?;
        Ok(organizer_id)
    }

    async fn find_by_name(
        &self,
        name: &OrganizerName,
    ) -> Result<Option<Organizer>, Box<dyn Error + Send + Sync>> {
        let find_result = Organizers::find()
            .filter(organizers::Column::Name.eq(&name.0))
            .one(&self.db)
            .await?;
        if let Some(db_organizer) = find_result {
            let name = OrganizerName::new(&db_organizer.name).map_err(|e| {
                ErrorHandlingUtils::invalid_request_data_format(&e.to_string(), Some(Box::new(e)))
            })?;
            let email = db_organizer
                .email
                .map(|e| {
                    Email::new(&e).map_err(|e| {
                        ErrorHandlingUtils::invalid_request_data_format(
                            &e.to_string(),
                            Some(Box::new(e)),
                        )
                    })
                })
                .transpose()?;
            let phone = db_organizer
                .phone
                .map(|e| {
                    Phone::new(&e).map_err(|e| {
                        ErrorHandlingUtils::invalid_request_data_format(
                            &e.to_string(),
                            Some(Box::new(e)),
                        )
                    })
                })
                .transpose()?;
            let tg_account = db_organizer
                .tg_account
                .map(|e| {
                    TgAccount::new(&e).map_err(|e| {
                        ErrorHandlingUtils::invalid_request_data_format(
                            &e.to_string(),
                            Some(Box::new(e)),
                        )
                    })
                })
                .transpose()?;
            let organizer = Organizer::new(
                OrganizerID::<i32>::new(db_organizer.id),
                name,
                email,
                phone,
                tg_account,
            );
            return Ok(Some(organizer));
        }
        Ok(None)
    }

    async fn find_by_phone(
        &self,
        phone: &Phone,
    ) -> Result<Option<Organizer>, Box<dyn Error + Send + Sync>> {
        let find_result = Organizers::find()
            .filter(organizers::Column::Phone.eq(&phone.0))
            .one(&self.db)
            .await?;
        if let Some(db_organizer) = find_result {
            let name = OrganizerName::new(&db_organizer.name).map_err(|e| {
                ErrorHandlingUtils::invalid_request_data_format(&e.to_string(), Some(Box::new(e)))
            })?;
            let email = db_organizer
                .email
                .map(|e| {
                    Email::new(&e).map_err(|e| {
                        ErrorHandlingUtils::invalid_request_data_format(
                            &e.to_string(),
                            Some(Box::new(e)),
                        )
                    })
                })
                .transpose()?;
            let phone = db_organizer
                .phone
                .map(|e| {
                    Phone::new(&e).map_err(|e| {
                        ErrorHandlingUtils::invalid_request_data_format(
                            &e.to_string(),
                            Some(Box::new(e)),
                        )
                    })
                })
                .transpose()?;
            let tg_account = db_organizer
                .tg_account
                .map(|e| {
                    TgAccount::new(&e).map_err(|e| {
                        ErrorHandlingUtils::invalid_request_data_format(
                            &e.to_string(),
                            Some(Box::new(e)),
                        )
                    })
                })
                .transpose()?;
            let organizer = Organizer::new(
                OrganizerID::<i32>::new(db_organizer.id),
                name,
                email,
                phone,
                tg_account,
            );
            return Ok(Some(organizer));
        }
        Ok(None)
    }

    async fn find_by_email(
        &self,
        email: &Email,
    ) -> Result<Option<Organizer>, Box<dyn Error + Send + Sync>> {
        let find_result = Organizers::find()
            .filter(organizers::Column::Email.eq(&email.0))
            .one(&self.db)
            .await?;
        if let Some(db_organizer) = find_result {
            let name = OrganizerName::new(&db_organizer.name).map_err(|e| {
                ErrorHandlingUtils::invalid_request_data_format(&e.to_string(), Some(Box::new(e)))
            })?;
            let email = db_organizer
                .email
                .map(|e| {
                    Email::new(&e).map_err(|e| {
                        ErrorHandlingUtils::invalid_request_data_format(
                            &e.to_string(),
                            Some(Box::new(e)),
                        )
                    })
                })
                .transpose()?;
            let phone = db_organizer
                .phone
                .map(|e| {
                    Phone::new(&e).map_err(|e| {
                        ErrorHandlingUtils::invalid_request_data_format(
                            &e.to_string(),
                            Some(Box::new(e)),
                        )
                    })
                })
                .transpose()?;
            let tg_account = db_organizer
                .tg_account
                .map(|e| {
                    TgAccount::new(&e).map_err(|e| {
                        ErrorHandlingUtils::invalid_request_data_format(
                            &e.to_string(),
                            Some(Box::new(e)),
                        )
                    })
                })
                .transpose()?;
            let organizer = Organizer::new(
                OrganizerID::<i32>::new(db_organizer.id),
                name,
                email,
                phone,
                tg_account,
            );
            return Ok(Some(organizer));
        }
        Ok(None)
    }

    async fn find_by_tg_account(
        &self,
        tg_account: &TgAccount,
    ) -> Result<Option<Organizer>, Box<dyn Error + Send + Sync>> {
        let find_result = Organizers::find()
            .filter(organizers::Column::TgAccount.eq(&tg_account.0))
            .one(&self.db)
            .await?;
        if let Some(db_organizer) = find_result {
            let name = OrganizerName::new(&db_organizer.name).map_err(|e| {
                ErrorHandlingUtils::invalid_request_data_format(&e.to_string(), Some(Box::new(e)))
            })?;
            let email = db_organizer
                .email
                .map(|e| {
                    Email::new(&e).map_err(|e| {
                        ErrorHandlingUtils::invalid_request_data_format(
                            &e.to_string(),
                            Some(Box::new(e)),
                        )
                    })
                })
                .transpose()?;
            let phone = db_organizer
                .phone
                .map(|e| {
                    Phone::new(&e).map_err(|e| {
                        ErrorHandlingUtils::invalid_request_data_format(
                            &e.to_string(),
                            Some(Box::new(e)),
                        )
                    })
                })
                .transpose()?;
            let tg_account = db_organizer
                .tg_account
                .map(|e| {
                    TgAccount::new(&e).map_err(|e| {
                        ErrorHandlingUtils::invalid_request_data_format(
                            &e.to_string(),
                            Some(Box::new(e)),
                        )
                    })
                })
                .transpose()?;
            let organizer = Organizer::new(
                OrganizerID::<i32>::new(db_organizer.id),
                name,
                email,
                phone,
                tg_account,
            );
            return Ok(Some(organizer));
        }
        Ok(None)
    }

    async fn search(
        &self,
        name: &str,
        pagination: PaginationRequestSanitized,
    ) -> Result<Vec<Organizer>, Box<dyn Error + Send + Sync>> {
        let offset = pagination.get_offset();
        let limit = pagination.get_page_size();
        let search_result = Organizers::find()
            .offset(offset)
            .limit(limit)
            .filter(
                Expr::expr(Func::lower(Expr::col(organizers::Column::Name)))
                    .like(format!("%{}%", name)),
            )
            .all(&self.db)
            .await?;
        let mut result: Vec<domain::entities::organizer::Organizer<i32>> = vec![];
        for db_organizer in search_result {
            let name = OrganizerName::new(&db_organizer.name).map_err(|e| {
                ErrorHandlingUtils::invalid_request_data_format(&e.to_string(), Some(Box::new(e)))
            })?;
            let email = db_organizer
                .email
                .map(|e| {
                    Email::new(&e).map_err(|e| {
                        ErrorHandlingUtils::invalid_request_data_format(
                            &e.to_string(),
                            Some(Box::new(e)),
                        )
                    })
                })
                .transpose()?;
            let phone = db_organizer
                .phone
                .map(|e| {
                    Phone::new(&e).map_err(|e| {
                        ErrorHandlingUtils::invalid_request_data_format(
                            &e.to_string(),
                            Some(Box::new(e)),
                        )
                    })
                })
                .transpose()?;
            let tg_account = db_organizer
                .tg_account
                .map(|e| {
                    TgAccount::new(&e).map_err(|e| {
                        ErrorHandlingUtils::invalid_request_data_format(
                            &e.to_string(),
                            Some(Box::new(e)),
                        )
                    })
                })
                .transpose()?;
            let organizer = Organizer::new(
                OrganizerID::<i32>::new(db_organizer.id),
                name,
                email,
                phone,
                tg_account,
            );
            result.push(organizer);
        }
        Ok(result)
    }

    async fn get_last_page_number(
        &self,
        page_size: u64,
    ) -> Result<u64, Box<dyn Error + Send + Sync>> {
        let count = Organizers::find().count(&self.db).await?;
        let max_page = count / page_size;
        Ok(max_page)
    }
}
