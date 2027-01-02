#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Failed to publish MQTT HomeAssistant sensor autodiscovery message: {0}")]
    HaDiscovery(#[source] Box<rumqttc::v5::ClientError>),

    #[error("Failed to publish MQTT sensor measurement: {0}")]
    SensorPublish(#[source] Box<rumqttc::v5::ClientError>),

    #[error("Failed to publish MQTT availability message: {0}")]
    OnlinePublish(#[source] Box<rumqttc::v5::ClientError>),
}
