// Pinnothera's internal structs and enums

// Standard Library Imports
use std::collections::BTreeMap;

// Third Party Imports
use aws_sdk_sqs::model::QueueAttributeName;
use easy_error::{bail, Terminator};
use k8s_openapi::api::core::v1::ConfigMap;
use kube::{api::Api as K8sAPI, Client as K8sClient};
use serde::Deserialize;

// <editor-fold desc="// Type Aliases ...">

pub(crate) type SNSTopicARN = String;
pub(crate) type SQSQueueARN = String;
pub(crate) type SQSQueueURL = String;
pub(crate) type SQSQueueName = String;

pub(crate) type ParsedPinnConfig = BTreeMap<SQSQueueName, SQSQueueConfig>;

// </editor-fold desc="// Type Aliases ...">

// <editor-fold desc="// EnvName enum ...">

#[derive(Eq, Copy, Clone, Debug, PartialEq)]
pub(crate) enum EnvName {
    QA,
    QE,
    Dev,
    Prod,
    Test,
    Local,
    Preview,
    Unknown,
}

impl EnvName {
    pub fn from<T: AsRef<str>>(value: Option<T>) -> EnvName {
        if value.is_none() {
            return EnvName::Unknown;
        }

        match value.unwrap().as_ref().to_uppercase().as_str() {
            "QE" => EnvName::QE,
            "Q" | "QA" => EnvName::QA,
            "L" | "LOCAL" => EnvName::Local,
            "PRE" | "PREVIEW" => EnvName::Preview,
            "T" | "TEST" | "TESTING" => EnvName::Test,
            "D" | "DEV" | "DEVELOPMENT" => EnvName::Dev,
            "P" | "PROD" | "PRODUCTION" => EnvName::Prod,
            _ => EnvName::Unknown,
        }
    }

    pub fn as_suffix(&self) -> &str {
        match self {
            EnvName::QA => "qa",
            EnvName::QE => "qe",
            EnvName::Dev => "dev",
            EnvName::Prod => "prod",
            EnvName::Test => "test",
            EnvName::Local => "local",
            EnvName::Preview => "preview",
            EnvName::Unknown => "unknown",
        }
    }

    pub fn is_local(&self) -> bool {
        *self == EnvName::Local
    }

    pub fn is_unknown(&self) -> bool {
        *self == EnvName::Unknown
    }
}

impl Default for EnvName {
    fn default() -> Self {
        Self::Unknown
    }
}

impl<T: AsRef<str>> From<T> for EnvName {
    fn from(value: T) -> Self {
        EnvName::from(Some(value))
    }
}

// </editor-fold desc="// EnvName ...">

// <editor-fold desc="// FIFO Utilities ...">

pub(crate) struct ResourceName;

impl ResourceName {
    pub fn is_fifo<T: AsRef<str>>(name: T) -> bool {
        name.as_ref().ends_with(".fifo")
    }


    pub fn with_suffix<T: AsRef<str>>(name: T, suffix: &str) -> String {
        let name = name.as_ref();
        if Self::is_fifo(name) {
            // must end in .fifo, so env suffix must come before
            let base_name = &name[..name.len() - 5];
            format!("{}-{}.fifo", base_name, suffix)
        } else {
            format!("{}-{}", name, suffix)
        }
    }
}

// </editor-fold desc="// FIFO Utilities ...">

// <editor-fold desc="// SQSQueueConfig ...">

#[derive(Clone, Debug, Default, Deserialize)]
pub(crate) struct SQSQueueConfig {
    pub topics: Vec<String>,
    /// Seconds a received message stays hidden from other consumers, from 0 to 43200.
    /// Set it longer than the longest job a consumer runs, or SQS hands a message that's
    /// still being worked to a second consumer. When it's unset, pinnothera leaves the
    /// queue's current value alone.
    #[serde(default, rename = "visibilityTimeout")]
    pub visibility_timeout: Option<u32>,
    /// Seconds a receive waits for a message to arrive when the consumer doesn't pass its own
    /// wait, from 0 to 20. Above 0, every receive is a long poll, which checks all of SQS's
    /// servers instead of a sample, so it rarely comes back empty while messages are waiting.
    /// When it's unset, pinnothera leaves the queue's current value alone.
    #[serde(default, rename = "receiveMessageWaitTimeSeconds")]
    pub receive_message_wait_time_seconds: Option<u32>,
}

/// The longest visibility timeout SQS accepts, 12 hours in seconds.
pub(crate) const MAX_VISIBILITY_TIMEOUT: u32 = 43_200;

/// The longest receive wait SQS accepts, in seconds.
pub(crate) const MAX_RECEIVE_MESSAGE_WAIT_TIME_SECONDS: u32 = 20;

/// A queue attribute measured in seconds: its SQS name, how logs describe it, and its value.
pub(crate) type TimingAttribute = (QueueAttributeName, &'static str, u32);

/// The description, value, and limit of a timing attribute that's over SQS's limit.
pub(crate) type TimingAttributeOverLimit = (&'static str, u32, u32);

impl SQSQueueConfig {
    /// The timing attributes this config sets. Every one is checked against SQS's limit first,
    /// so a config with any value over its limit sets none of them.
    pub(crate) fn timing_attributes(&self) -> Result<Vec<TimingAttribute>, TimingAttributeOverLimit> {
        let configured = [
            (
                QueueAttributeName::VisibilityTimeout,
                "visibility timeout",
                self.visibility_timeout,
                MAX_VISIBILITY_TIMEOUT,
            ),
            (
                QueueAttributeName::ReceiveMessageWaitTimeSeconds,
                "receive message wait time",
                self.receive_message_wait_time_seconds,
                MAX_RECEIVE_MESSAGE_WAIT_TIME_SECONDS,
            ),
        ];

        let mut attributes = Vec::new();
        for (attribute, description, seconds, max_seconds) in configured {
            let Some(seconds) = seconds else { continue };
            if seconds > max_seconds {
                return Err((description, seconds, max_seconds));
            }
            attributes.push((attribute, description, seconds));
        }

        Ok(attributes)
    }
}

// </editor-fold desc="// SQSQueueConfig struct ...">

// <editor-fold desc="// PinnConfig ...">

#[derive(Clone, Debug, Default, Deserialize)]
pub(crate) struct PinnConfig(ParsedPinnConfig);

impl std::ops::Deref for PinnConfig {
    type Target = ParsedPinnConfig;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl PinnConfig {
    #[allow(dead_code)]
    pub fn for_unknown_env() -> Result<(EnvName, PinnConfig), Terminator> {
        Ok((EnvName::Unknown, Self::default()))
    }

    pub fn from_json<T: AsRef<str>>(data: T) -> Result<PinnConfig, Terminator> {
        let data: &str = data.as_ref();
        match serde_json::from_str::<PinnConfig>(data) {
            Ok(obj) => Ok(obj),
            Err(error) => {
                println!("Couldn't deserialize JSON data: {}", data);
                Err(error.into())
            }
        }
    }

    pub fn from_yaml<T: AsRef<str>>(data: T) -> Result<PinnConfig, Terminator> {
        let data: &str = data.as_ref();
        match serde_yaml::from_str::<PinnConfig>(data) {
            Ok(obj) => Ok(obj),
            Err(error) => {
                println!("Couldn't deserialize YAML data: {}", data);
                Err(error.into())
            }
        }
    }

    pub async fn from_cluster<T: AsRef<str>>(
        client: K8sClient,
        env_name: &Option<T>,
        namespace: &Option<T>,
        configmap_name: &T,
    ) -> Result<(EnvName, PinnConfig), Terminator> {
        // Ensure the name of the target configmap is usable
        let configmap_name: &str = configmap_name.as_ref();

        // Read `ConfigMap`s in the specified (or default) namespace
        // into the typed interface from k8s-openapi
        let (config_maps, namespace): (K8sAPI<ConfigMap>, String) = if let Some(value) = &namespace
        {
            (
                K8sAPI::namespaced(client, value.as_ref()),
                format!("cluster namespace '{}'", value.as_ref()),
            )
        } else {
            (
                K8sAPI::default_namespaced(client),
                "the current cluster namespace".to_string(),
            )
        };

        // Use the typed interface to pull the namespace's
        // pinnothera configuration (if it exists)
        let pinn_confmap: ConfigMap = match config_maps.get_opt(configmap_name).await? {
            Some(obj) => obj,
            None => {
                println!(
                    "No `ConfigMap` named '{}' in {}!",
                    configmap_name, &namespace
                );
                bail!("")
            }
        };

        // Pull out the ConfigMap's `annotations` element (if it exists)
        let annotations: BTreeMap<String, String> = match pinn_confmap.metadata.annotations {
            Some(obj) => obj,
            None => BTreeMap::new(),
        };

        let env_name: EnvName = match env_name {
            Some(value) => EnvName::from(Some(value)),
            None => EnvName::from(annotations.get("app-env")),
        };

        // Pull out the ConfigMap's `data` element (if it exists)
        let confs_map: BTreeMap<String, String> = match pinn_confmap.data {
            Some(obj) => obj,
            None => {
                println!(
                    "The '{}' `ConfigMap` retrieved from {} has no `data` element!",
                    configmap_name, &namespace,
                );
                bail!("")
            }
        };

        // Parse the data from the first recognized key and return it
        if let Some(data) = confs_map.get("json") {
            return match Self::from_json(data) {
                Ok(config) => Ok((env_name, config)),
                Err(error) => Err(error),
            };
        } else if let Some(data) = confs_map.get("yaml") {
            return match Self::from_yaml(data) {
                Ok(config) => Ok((env_name, config)),
                Err(error) => Err(error),
            };
        };

        println!("The `data` element in the '{}' ConfigMap retrieved from {} has no pinnothera-recognized keys!", configmap_name, &namespace, );

        bail!("")
    }
}

// </editor-fold desc="// PinnConfig struct ...">

#[cfg(test)]
mod tests {
    use super::{PinnConfig, QueueAttributeName, SQSQueueConfig, TimingAttribute, TimingAttributeOverLimit};

    #[test]
    fn reads_a_queue_visibility_timeout() {
        let config = PinnConfig::from_yaml(
            "jobs:\n  topics:\n    - job-requested\n  visibilityTimeout: 900\n",
        )
        .unwrap();

        assert_eq!(config["jobs"].visibility_timeout, Some(900));
        assert_eq!(config["jobs"].topics, vec!["job-requested"]);
    }

    #[test]
    fn leaves_the_visibility_timeout_unset_when_omitted() {
        let config = PinnConfig::from_json(r#"{"jobs": {"topics": []}}"#).unwrap();

        assert_eq!(config["jobs"].visibility_timeout, None);
    }

    #[test]
    fn rejects_a_negative_visibility_timeout() {
        assert!(PinnConfig::from_yaml("jobs:\n  topics: []\n  visibilityTimeout: -1\n").is_err());
    }

    #[test]
    fn reads_a_queue_receive_message_wait_time() {
        let config = PinnConfig::from_yaml(
            "jobs:\n  topics:\n    - job-requested\n  receiveMessageWaitTimeSeconds: 20\n",
        )
        .unwrap();

        assert_eq!(config["jobs"].receive_message_wait_time_seconds, Some(20));
        assert_eq!(config["jobs"].visibility_timeout, None);
    }

    #[test]
    fn leaves_the_receive_message_wait_time_unset_when_omitted() {
        let config = PinnConfig::from_json(r#"{"jobs": {"topics": [], "visibilityTimeout": 600}}"#).unwrap();

        assert_eq!(config["jobs"].receive_message_wait_time_seconds, None);
        assert_eq!(config["jobs"].visibility_timeout, Some(600));
    }

    #[test]
    fn rejects_a_negative_receive_message_wait_time() {
        assert!(PinnConfig::from_yaml("jobs:\n  topics: []\n  receiveMessageWaitTimeSeconds: -1\n").is_err());
    }

    fn timing(visibility_timeout: Option<u32>, receive_wait: Option<u32>) -> Result<Vec<TimingAttribute>, TimingAttributeOverLimit> {
        let config = SQSQueueConfig {
            topics: vec![],
            visibility_timeout,
            receive_message_wait_time_seconds: receive_wait,
        };
        config.timing_attributes()
    }

    fn visibility(seconds: u32) -> TimingAttribute {
        (QueueAttributeName::VisibilityTimeout, "visibility timeout", seconds)
    }

    fn receive_wait(seconds: u32) -> TimingAttribute {
        (QueueAttributeName::ReceiveMessageWaitTimeSeconds, "receive message wait time", seconds)
    }

    #[test]
    fn accepts_every_timing_value_up_to_the_sqs_limit() {
        assert_eq!(timing(Some(0), Some(0)), Ok(vec![visibility(0), receive_wait(0)]));
        assert_eq!(timing(Some(43_200), Some(20)), Ok(vec![visibility(43_200), receive_wait(20)]));
    }

    #[test]
    fn rejects_a_timing_value_over_the_sqs_limit() {
        assert_eq!(timing(None, Some(21)), Err(("receive message wait time", 21, 20)));
        assert_eq!(timing(Some(43_201), None), Err(("visibility timeout", 43_201, 43_200)));
    }

    #[test]
    fn sets_nothing_when_any_timing_value_is_over_its_limit() {
        assert_eq!(timing(Some(600), Some(21)), Err(("receive message wait time", 21, 20)));
    }

    #[test]
    fn sets_only_the_timing_attributes_the_config_gives() {
        assert_eq!(timing(None, None), Ok(vec![]));
        assert_eq!(timing(None, Some(20)), Ok(vec![receive_wait(20)]));
    }
}
