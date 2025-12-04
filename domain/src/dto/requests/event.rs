use serde::Deserialize;

#[derive(Clone, Deserialize, Debug)]
pub struct EventCreationRequest {
    pub title: String,
    pub description: String,
    // pub user_id: String,
    pub location_id: String,
    pub organizer_id: String,
    pub category_ids: Vec<String>,
    pub latitude: f64,
    pub longitude: f64,
    pub start_datetime: String,
    pub end_datetime: String,
    pub image_path: String,
}

#[derive(Clone, Deserialize)]
pub struct EventEditRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
    // pub user_id: Option<String>,
    pub location_id: Option<String>,
    pub organizer_id: Option<String>,
    pub category_ids: Option<Vec<String>>,
    pub latitude: Option<String>,
    pub longitude: Option<String>,
    pub start_datetime: Option<String>,
    pub end_datetime: Option<String>,
    pub image_path: Option<String>,
}

impl EventCreationRequest {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        title: String,
        description: String,
        // user_id: String,
        location_id: String,
        organizer_id: String,
        category_ids: Vec<String>,
        latitude: f64,
        longitude: f64,
        start_datetime: String,
        end_datetime: String,
        image_path: String,
    ) -> Self {
        Self {
            title,
            description,
            // user_id,
            location_id,
            organizer_id,
            category_ids,
            latitude,
            longitude,
            start_datetime,
            end_datetime,
            image_path,
        }
    }
}

// pub struct EventCreationRequestBuilder {
//     title: String,
//     description: String,
//     user_id: String,
//     location_id: String,
//     organizer_id: String,
//     category_ids: Vec<String>,
//     latitude: f64,
//     longitude: f64,
//     start_datetime: String,
//     end_datetime: String,
//     image_path: String,
// }

// impl EventCreationRequestBuilder {
//     pub fn new() -> Self {
//         Self {
//             title: String::new(),
//             description: String::new(),
//             user_id: String::new(),
//             location_id: String::new(),
//             organizer_id: String::new(),
//             category_ids: Vec::<String>::new(),
//             latitude: 0.0,
//             longitude: 0.0,
//             start_datetime: String::new(),
//             end_datetime: String::new(),
//             image_path: String::new(),
//         }
//     }
//     pub fn with_title(mut self, title: &str) -> Self {
//         self.title = title.to_string();
//         self
//     }
//     pub fn with_description(mut self, description: &str) -> Self {
//         self.description = description.to_string();
//         self
//     }
//     pub fn with_user_id(mut self, user_id: &str) -> Self {
//         self.user_id = user_id.to_string();
//         self
//     }
//     pub fn with_location_id(mut self, location_id: &str) -> Self {
//         self.location_id = location_id.to_string();
//         self
//     }
//     pub fn with_organizer_id(mut self, organizer_id: &str) -> Self {
//         self.organizer_id = organizer_id.to_string();
//         self
//     }
//     pub fn with_category_ids(mut self, category_ids: Vec<&str>) -> Self {
//         self.category_ids = category_ids
//             .into_iter()
//             .map(|s| s.to_string())
//             .collect::<Vec<String>>();
//         self
//     }
//     pub fn with_latitude(mut self, latitude: &str) -> Self {
//         self.latitude = latitude.to_string();
//         self
//     }
//     pub fn with_longitude(mut self, longitude: &str) -> Self {
//         self.longitude = longitude.to_string();
//         self
//     }
//     pub fn with_start_datetime(mut self, start_datetime: &str) -> Self {
//         self.start_datetime = start_datetime.to_string();
//         self
//     }
//     pub fn with_end_datetime(mut self, end_datetime: &str) -> Self {
//         self.end_datetime = end_datetime.to_string();
//         self
//     }
//     pub fn with_image_path(mut self, image_path: &str) -> Self {
//         self.image_path = image_path.to_string();
//         self
//     }
//     pub fn build(self) -> EventCreationRequest {
//         EventCreationRequest {
//             title: self.title,
//             description: self.description,
//             user_id: self.user_id,
//             location_id: self.location_id,
//             organizer_id: self.organizer_id,
//             category_ids: self.category_ids,
//             latitude: self.latitude,
//             longitude: self.longitude,
//             start_datetime: self.start_datetime,
//             end_datetime: self.end_datetime,
//             image_path: self.image_path,
//         }
//     }
// }

// impl Default for EventCreationRequestBuilder {
//     fn default() -> Self {
//         Self::new()
//     }
// }
