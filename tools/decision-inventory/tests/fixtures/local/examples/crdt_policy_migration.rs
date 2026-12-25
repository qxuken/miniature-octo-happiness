#[cfg(test)]
mod tests_local {
    #[test]
    fn convergence_scenario() {
        assert_eq!(super::main(), Ok(()));
    }
}

#[cfg(test)]
mod tests_handoff {
    use super::*;

    #[test]
    fn transition_rejects_each_invalid_policy_component() {
        assert_eq!(validate_transition(OLD, NEW), Ok(()));
        for candidate in [
            Policy {
                collection: [0; 16],
                ..NEW
            },
            Policy {
                collection: OLD.collection,
                ..NEW
            },
            Policy {
                generation: OLD.generation,
                ..NEW
            },
            Policy {
                actors: [[0; 16], NEW.actors[1]],
                ..NEW
            },
            Policy {
                actors: [NEW.actors[1], NEW.actors[0]],
                ..NEW
            },
            Policy {
                actors: [OLD.actors[1], NEW.actors[1]],
                ..NEW
            },
        ] {
            assert_eq!(validate_transition(OLD, candidate), Err(Error::Invalid));
        }
    }

    #[test]
    fn review_requires_agreement_and_copies_every_visible_entry() -> Result<()> {
        let db = Database::new()?;
        let left =
            Replica::<OldProgress>::enroll(&db, db.create_collection()?, OLD, OLD.actors[0])?;
        left.update(|s, actor| {
            s.planned.insert(4, actor)?;
            s.planned.insert(7, actor)?;
            s.resolve_goal(actor, Default::default(), 45)?;
            assert_eq!(
                s.resolve_goal(actor, Default::default(), 90),
                Err(Error::Conflict)
            );
            Ok(())
        })?;
        let state = left.read()?;
        assert_eq!(review(state, OldProgress::default()), Err(Error::Conflict));
        let visible = review(state, state)?;
        assert_eq!(visible.weekly_goal, Some(45));
        assert_eq!(visible.planned.iter().collect::<Vec<_>>(), [4, 7]);
        Ok(())
    }

    #[test]
    fn staging_preserves_both_absence_and_present_values() -> Result<()> {
        for populated in [true, false] {
            let mut visible = review(OldProgress::default(), OldProgress::default())?;
            if populated {
                for id in [1, 2] {
                    visible.completed.insert(id)?;
                    visible.planned.insert(id + 2)?;
                }
                visible.seconds = 120;
                visible.weekly_goal = Some(45);
                visible.session_limit = Some(20);
            }
            let a = Database::new()?;
            let b = Database::new()?;
            let (left, right) = stage_pair(&a, &b, OLD, NEW, visible)?;
            for actual in [left.read()?, right.read()?] {
                assert_eq!(actual.completed, visible.completed);
                assert!(actual.planned.iter().eq(visible.planned.iter()));
                assert_eq!(actual.practice_seconds.total(), visible.seconds);
                assert_eq!(actual.weekly_goal.effective_value(), visible.weekly_goal);
                assert_eq!(
                    actual.session_limit.effective_value(),
                    visible.session_limit
                );
            }
        }
        Ok(())
    }
}
