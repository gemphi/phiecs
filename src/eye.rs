//! The eye (docs/167): active vision as a sensor an agent watches.
//! phi-oml's thesis — movement generates data — lands here as one move:
//! the eye twitches, the flow field sorts the scene by parallax, and the
//! field is told as rows. Seeing is telling, as watching the kit is.

use crate::agent::Agent;
use crate::kit::eye::Flow;
use crate::Row;

/// One twitch of the eye: `who` is told the scene under its own scope
/// `sight` (narrowed by the persona's `context` exactly as the kit is).
/// Returns how many rows the agent heard.
pub fn see(who: &mut dyn Agent, flow: &Flow, angle: f64) -> usize {
    let allowed = |s: &str| {
        let ctx = &who.persona().context;
        ctx.is_empty() || ctx.iter().any(|c| c == "sight" || c == "track" || s == format!("scope:{c}") || s.starts_with(&format!("scope:{c}/")))
    };
    let rows: Vec<Row> = flow.rows("sight", angle).into_iter().filter(|r| allowed("scope:sight") || allowed(&r.other)).collect();
    let n = rows.len();
    who.tell(&rows);
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::eye::Aoc;
    use crate::persona::Persona;
    use crate::world::World;

    /// The smallest agent: a persona and the world it was told (phiano's
    /// `Being` is the same two fields; it lives above this crate).
    struct Witness {
        persona: Persona,
        world: World,
    }

    impl Agent for Witness {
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

    #[test]
    fn seeing_is_telling_and_asking_works_after() {
        let p = Persona::from_md("---\nname: Dancer\nseeds: step\nkinds: does, within, says\ncontext: sight\n---\n").unwrap();
        let mut b = Witness { persona: p, world: World::new() };
        let mut f = Flow::new();
        f.see("hand", Aoc::new(0.4, 3.0));
        f.see("table", Aoc::new(1.1, 1.0));
        f.see("wall", Aoc::new(2.0, 0.2));
        let n = see(&mut b, &f, 0.25);
        assert_eq!(n, 9);
        assert_eq!(b.ask("hand", "does")[0].0, "near", "the eye's parallax became the agent's answer");
        assert!(b.told() > 0);
    }
}
