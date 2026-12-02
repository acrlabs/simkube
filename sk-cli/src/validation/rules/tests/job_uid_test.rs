use assertables::*;
use serde_json::json;
use sk_core::prelude::*;

use super::*;

#[fixture]
fn depl_event(test_deployment: DynamicObject) -> TraceEvent {
    TraceEvent {
        ts: 2,
        // its probably slightly inefficient but test against two in case there are weird errors there
        applied_objs: vec![test_deployment.clone(), test_deployment.clone()],
        deleted_objs: vec![],
    }
}
#[fixture]
fn job_depl_event(test_deployment: DynamicObject, test_job: DynamicObject) -> TraceEvent {
    TraceEvent {
        ts: 2,
        // its probably slightly inefficient but test against two in case there are weird errors there
        applied_objs: vec![test_deployment.clone(), test_job.clone()],
        deleted_objs: vec![],
    }
}

#[rstest]
#[case::template_metadata_labels(|obj: &mut DynamicObject, deny_key: &str| {
    obj.data["spec"]["template"]["metadata"]["labels"] = json!({deny_key: "foo"});
})]
#[case::metadata_labels(|obj: &mut DynamicObject, deny_key: &str| {
    obj.metadata.labels = serde_json::from_value(json!({deny_key: "foo"})).unwrap();
})]
#[rstest]
#[case::spec_selector(|obj: &mut DynamicObject, _: &str| {
    obj.data["spec"]["selector"] = json!({"foo": "bar"});
})]
fn test_job_uid(
    mut job_depl_event: TraceEvent,
    test_trace_config: TracerConfig,
    #[values(
        "batch.kubernetes.io/controller-uid",
        "batch.kubernetes.io/job-name",
        "controller-uid",
        "job-name"
    )]
    deny_key: &str,
    #[case] mk_trace_event: fn(&mut DynamicObject, &str),
) {
    //logging of what goes wrong here would be great for debugging
    let mut v = job_uid::validator();
    mk_trace_event(&mut job_depl_event.applied_objs[1], deny_key);
    let failed_indices = v.check_next_event(&job_depl_event, &test_trace_config).unwrap();
    assert_bag_eq!(failed_indices, &[1]);
}
#[rstest]
fn test_job_uid_validator_scoped_to_job_only(mut job_depl_event: TraceEvent, test_trace_config: TracerConfig) {
    let mut v = job_uid::validator();
    job_depl_event.applied_objs[0].data["spec"] = json!({"selector": "foo"});
    let failed_indices = v.check_next_event(&job_depl_event, &test_trace_config).unwrap();
    assert_bag_eq!(failed_indices, &[]);
}
