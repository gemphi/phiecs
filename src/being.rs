//! The one concrete agent: a persona and the world it was told. The
//! constructors that read quests or code live in `phient::relate::being`.
use crate::agent::Agent;
use crate::persona::Persona;
use crate::world::World;
use std::path::Path;

/// The one concrete agent: a persona and the world it was told.
pub struct Being {
    pub persona: Persona,
    pub world: World,
}

impl Being {
    /// A persona that has been told nothing yet.
    pub fn new(persona: Persona) -> Self {
        Self { persona, world: World::new() }
    }
}

/// The persona files under `dir`: every `*.md` but `README.md`, sorted.
pub fn persona_files(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut v: Vec<_> = std::fs::read_dir(dir)
        .map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    v.retain(|p| p.extension().is_some_and(|x| x == "md") && p.file_name().is_some_and(|n| n != "README.md"));
    v.sort();
    v
}

impl Agent for Being {
    fn persona(&self) -> &Persona {
        &self.persona
    }
    fn world(&self) -> &World {
        &self.world
    }
    fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::Kit;
    use crate::Row;

    #[test]
    fn a_being_is_told_watches_and_answers() {
        let p = Persona::from_md("---\nname: Sailor\nseeds: boat\nkinds: has\nkudos: 8\n---\n").unwrap();
        let mut b = Being::new(p);
        assert_eq!((b.told(), b.kudos(), b.name()), (0, 8, "Sailor"));
        b.tell(&[Row::new("boat", "has", "sail"), Row::new("boat", "has", "rope"), Row::new("boat", "has", "sail")]);
        assert_eq!(b.told(), 2, "an edge told twice is one edge, counted twice");
        assert_eq!(b.ask("boat", "has")[0].0, "sail");
        assert!(b.ask("boat", "is-a").is_empty(), "a kind never told calls for nothing");
        let before = b.told();
        b.watch(&Kit::new());
        assert!(b.told() > before, "watching the kit tells the body");
        assert!(b.world.lexicon.get("scope:body").is_some());
    }

    #[test]
    fn a_context_narrows_what_is_watched() {
        let p = Persona::from_md("---\nname: Face\nseeds: smile\nkinds: has\ncontext: body/face\n---\n").unwrap();
        let mut b = Being::new(p);
        b.watch(&Kit::new());
        assert!(b.world.lexicon.get("scope:body/face").is_some());
        assert!(b.world.lexicon.get("scope:track").is_none(), "the track is outside its context");
        assert!(b.told() > 0);
    }
}
