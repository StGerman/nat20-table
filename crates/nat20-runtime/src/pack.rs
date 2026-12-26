//! The prompt pack on the device (CON-97, design `docs/design/agents-on-device-design.md` §6): the
//! runtime takes a table's pack once, checks that it came whole and that it can read it, and opens
//! every agent's sessions from it.

use std::collections::HashMap;
use std::pin::Pin;
use std::sync::Arc;

use nat20_seat_contract::{AgentPack, PACK_VERSIONS, PackAgent, PackVersions};
use sha2::{Digest, Sha256};

use crate::agents::AgentSetup;
use crate::body::FunctionTool;
use crate::briefing::BriefingTemplates;
use crate::session::SessionConfig;
use crate::template::PromptFiles;

/// The bytes of a pack, or why they did not come.
pub type PackBytes = Pin<Box<dyn Future<Output = Result<Vec<u8>, String>> + Send>>;

/// Gets a table's pack by its id: `GET /table/{id}/pack/{pack}` on a device. It must end by itself,
/// also when the table is gone.
pub type PackSource = Arc<dyn Fn(String) -> PackBytes + Send + Sync>;

/// The file the sentences of a wake's briefing are in.
const BRIEFING: &str = "briefing";

/// A table's pack, read.
pub struct Pack {
    id: String,
    briefing: BriefingTemplates,
    agents: HashMap<String, AgentSetup>,
}

/// A pack's id: the sha256 of its bytes.
pub fn pack_id(bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    hash.iter().map(|b| format!("{b:02x}")).collect()
}

/// Whether a runtime that knows `known` can use a pack that needs `needed`.
pub fn can_read(known: &PackVersions, needed: &PackVersions) -> bool {
    needed.templates <= known.templates
        && needed.variables <= known.variables
        && needed.tools <= known.tools
        && needed.results <= known.results
}

impl Pack {
    /// Reads the pack of this id. Every agent's prompt is written here, so a pack with a part or a
    /// value missing fails before the game and never in the middle of it.
    pub fn read(id: &str, bytes: &[u8]) -> Result<Self, String> {
        if pack_id(bytes) != id {
            return Err("the prompt pack did not come whole".into());
        }
        let pack: AgentPack =
            serde_json::from_slice(bytes).map_err(|e| format!("the prompt pack: {e}"))?;
        if !can_read(&PACK_VERSIONS, &pack.versions) {
            return Err("the prompt pack is newer than this app".into());
        }
        let briefing = pack
            .files
            .get(BRIEFING)
            .ok_or("the prompt pack has no briefing file")?;
        let briefing = BriefingTemplates::parse(briefing)?;
        let files = PromptFiles::parse(&pack.files)?;
        let agents = pack
            .agents
            .into_iter()
            .map(|agent| Ok((agent.agent.clone(), setup(agent, &files)?)))
            .collect::<Result<_, String>>()?;
        Ok(Pack {
            id: id.into(),
            briefing,
            agents,
        })
    }

    /// Its id.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The templates its wakes' lines are written with.
    pub fn briefing(&self) -> &BriefingTemplates {
        &self.briefing
    }

    /// What an agent's session is opened with.
    pub fn setup(&self, agent: &str) -> Option<&AgentSetup> {
        self.agents.get(agent)
    }
}

fn setup(agent: PackAgent, files: &PromptFiles) -> Result<AgentSetup, String> {
    let instructions = files.write(&agent.prompt)?;
    let mut config = SessionConfig::new(&agent.agent, &agent.model, &agent.effort, &instructions);
    config.role = Some(agent.role);
    config.stop_on = agent.ends_on.into_iter().collect();
    let read_early = agent
        .tools
        .iter()
        .filter(|tool| tool.read_early)
        .map(|tool| tool.name.clone())
        .collect();
    let tools = agent
        .tools
        .into_iter()
        .map(|tool| FunctionTool {
            name: tool.name,
            description: tool.description,
            parameters: tool.parameters,
        })
        .collect();
    Ok(AgentSetup {
        config,
        tools,
        read_early,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use nat20_seat_contract::{PackTool, PieceJoin, PromptPiece};
    use serde_json::json;

    fn pack() -> AgentPack {
        let text = "# hail\n\nYou play {{who}}.\n".to_string();
        AgentPack {
            versions: PACK_VERSIONS,
            files: BTreeMap::from([
                ("player".to_string(), text),
                ("briefing".to_string(), "# happened\n\nSo:\n".to_string()),
            ]),
            agents: vec![PackAgent {
                agent: "kit".into(),
                role: "player".into(),
                model: "m".into(),
                effort: "low".into(),
                prompt: vec![PromptPiece {
                    file: "player".into(),
                    part: "hail".into(),
                    join: PieceJoin::Paragraph,
                    values: BTreeMap::from([("who".to_string(), "Kit".to_string())]),
                }],
                tools: vec![PackTool {
                    name: "say".into(),
                    description: "Says it.".into(),
                    parameters: json!({"type": "object", "properties": {}}),
                    read_early: true,
                }],
                ends_on: BTreeMap::from([("card".to_string(), vec!["say".to_string()])]),
            }],
        }
    }

    fn read(pack: &AgentPack) -> Result<Pack, String> {
        let bytes = serde_json::to_vec(pack).expect("the pack's bytes");
        Pack::read(&pack_id(&bytes), &bytes)
    }

    #[test]
    fn an_agent_is_opened_from_the_pack_alone() {
        let read = read(&pack()).expect("the pack");
        let kit = read.setup("kit").expect("Kit");
        assert_eq!(kit.config.system_prompt, "You play Kit.");
        assert_eq!(kit.config.stop_on["card"], ["say"]);
        assert_eq!(kit.read_early, ["say"]);
        assert_eq!(kit.tools[0].name, "say");
        assert!(read.setup("ilsa").is_none());
    }

    #[test]
    fn a_pack_the_runtime_cannot_use_is_refused_before_play() {
        let bytes = serde_json::to_vec(&pack()).expect("the pack's bytes");
        let cut = Pack::read(&pack_id(&bytes), &bytes[1..]);
        assert!(cut.is_err_and(|e| e.contains("whole")));
        let mut newer = pack();
        newer.versions.templates += 1;
        assert!(read(&newer).is_err_and(|e| e.contains("newer")));
        let mut unfilled = pack();
        unfilled.agents[0].prompt[0].values.clear();
        assert!(read(&unfilled).is_err_and(|e| e.contains("{{who}}")));
    }
}
