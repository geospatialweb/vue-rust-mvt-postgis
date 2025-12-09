use geojson::{Error, Feature};
use sqlx::FromRow;
use std::str::FromStr;
use tracing::warn;

use crate::{errors::ResponseError, types::GeoJsonResult};

/// [`JsonFeature`] struct with a json formatted GeoJSON feature returned from the [`get_json_features`] query.
#[derive(Debug, FromRow, PartialEq)]
pub struct JsonFeature {
    pub feature: String,
}

/// [`FeatureCollection`] unit struct.
pub struct FeatureCollection;

impl FeatureCollection {
    /// Create a GeoJSON feature collection from a vector of GeoJSON features.
    pub fn create_feature_collection(json_features: &[JsonFeature]) -> GeoJsonResult<geojson::FeatureCollection> {
        if !json_features.is_empty() {
            let features = create_features(json_features).map_err(|err| Box::new(ResponseError::GeoJson(err)))?;
            let fc = geojson::FeatureCollection {
                bbox: None,
                features,
                foreign_members: None,
            };
            Ok(fc)
        } else {
            let fc = geojson::FeatureCollection {
                bbox: None,
                features: vec![],
                foreign_members: None,
            };
            warn!("no json features returned from the sql query");
            Ok(fc)
        }
    }
}

/// Create a vector of GeoJSON features from a vector slice of [`JsonFeature`] strings formatted as a GeoJSON feature.
#[allow(clippy::result_large_err)]
fn create_features(json_features: &[JsonFeature]) -> Result<Vec<Feature>, Error> {
    json_features
        .iter()
        .map(|json_feature| Feature::from_str(&json_feature.feature))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_feature() -> String {
        String::from(
            r#"{"geometry":{"coordinates":[-76.011422,44.384362],"type":"Point"},"properties":{"description":"19 Reynolds Road, Lansdowne, ON. Open Monday to Friday 8:30am - 4:30pm","name":"Frontenac Arch Biosphere Office"},"type":"Feature"}"#,
        )
    }

    #[test]
    fn create_feature_collection_ok() {
        let feature = create_feature();
        let json_features = vec![JsonFeature { feature }];
        let fc = String::from(
            r#"{"features":[{"geometry":{"coordinates":[-76.011422,44.384362],"type":"Point"},"properties":{"description":"19 Reynolds Road, Lansdowne, ON. Open Monday to Friday 8:30am - 4:30pm","name":"Frontenac Arch Biosphere Office"},"type":"Feature"}],"type":"FeatureCollection"}"#,
        );
        let expected_fc = geojson::FeatureCollection::from_str(&fc).unwrap();
        let result = FeatureCollection::create_feature_collection(&json_features);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), expected_fc);
    }

    #[test]
    fn create_feature_collection_no_features() {
        let json_features = vec![];
        let expected_fc = geojson::FeatureCollection {
            bbox: None,
            features: vec![],
            foreign_members: None,
        };
        let result = FeatureCollection::create_feature_collection(&json_features);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), expected_fc);
    }

    #[test]
    fn create_features_ok() {
        let feature = create_feature();
        let geojson_feature = Feature::from_str(&feature).unwrap();
        let expected_geojson_features = vec![geojson_feature];
        let json_features = vec![JsonFeature { feature }];
        let result = create_features(&json_features);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), expected_geojson_features);
    }

    #[test]
    fn create_features_err() {
        let feature = create_feature().replace("Feature", "FeatureCollection");
        let json_features = vec![JsonFeature { feature }];
        let result = create_features(&json_features);
        assert!(matches!(result, Err(_)));
    }
}
