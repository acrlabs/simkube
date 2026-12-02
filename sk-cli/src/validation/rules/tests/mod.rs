mod job_uid_test;
mod missing_resources_test;
mod simkube_labels_test;
mod status_field_populated_test;
mod validate_all_test;

use std::collections::HashMap;

use sk_core::prelude::*;
use sk_testutils::*;

use super::*;

#[fixture]
fn test_trace_config() -> TracerConfig {
    TracerConfig {
        tracked_objects: HashMap::from([
            (
                DEPLOYMENT_GVK.clone(),
                TrackedObjectConfig {
                    pod_spec_template_paths: Some(vec!["/spec/template".into()]),
                    ..Default::default()
                },
            ),
            (
                JOB_GVK.clone(),
                TrackedObjectConfig {
                    pod_spec_template_paths: Some(vec!["/spec/template".into()]),
                    ..Default::default()
                },
            ),
            (SVC_ACCOUNT_GVK.clone(), Default::default()),
        ]),
        ..Default::default()
    }
}

#[fixture]
fn test_trace_config_two_pods() -> TracerConfig {
    TracerConfig {
        tracked_objects: HashMap::from([
            (
                GVK::new("fake", "v1", "TwoPods"),
                TrackedObjectConfig {
                    pod_spec_template_paths: Some(vec!["/spec/template1".into(), "/spec/template2".into()]),
                    ..Default::default()
                },
            ),
            (SVC_ACCOUNT_GVK.clone(), Default::default()),
        ]),
        ..Default::default()
    }
}
