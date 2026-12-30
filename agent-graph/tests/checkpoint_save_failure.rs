//! A run must not report success when its checkpoint could not be saved.
#![allow(clippy::expect_used)]

use async_trait::async_trait;
use ri_agent_graph::checkpoint::Checkpoint;
use ri_agent_graph::checkpointer::CheckpointSaver;
use ri_agent_graph::node;
use ri_agent_graph::prelude::*;

struct Failing;

#[async_trait]
impl CheckpointSaver for Failing {
    async fn save(&self, _: &Checkpoint) -> ri_agent_graph::Result<()> {
        Err(AgentGraphError::CheckpointError("disk full".into()))
    }
    async fn load(&self, _: &str) -> ri_agent_graph::Result<Option<Checkpoint>> {
        Ok(None)
    }
    async fn load_history(&self, _: &str) -> ri_agent_graph::Result<Vec<Checkpoint>> {
        Ok(Vec::new())
    }
    async fn clear(&self, _: &str) -> ri_agent_graph::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn a_failed_checkpoint_save_fails_the_run() {
    let graph = AgentGraph::builder()
        .add_node("a", node!(|_state| async move { Ok(()) }))
        .set_entry_point("a")
        .add_edge("a", END)
        .with_checkpointer(Failing)
        .build()
        .expect("graph");
    let error = graph
        .execute_with_config(
            "a",
            AgentState::new(),
            GraphConfig::default().with_thread_id("t"),
        )
        .await
        .expect_err("save failure must surface");
    assert!(
        error.to_string().contains("legacy checkpoint save failed"),
        "{error}"
    );
}
