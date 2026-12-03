use crate::scorecard::{render_scorecard, render_scorecard_text, SideTotals};

#[test]
fn zut_render_scorecard_text() {
    for (case, run, tessera_misses, fork_misses, prefix, suffix) in [
        (
            "empty groups",
            "Run: empty",
            vec![],
            vec![],
            "# Scorecards\n\nRun: empty\n\n",
            "\n### Tessera misses against the fork's\n\n\
             #### Tessera wrong where the fork is right (0)\nNone.\n\n\
             #### Both wrong: reason not named (0)\nNone.\n\n\
             #### Both wrong: edges (0)\nNone.\n\n\
             #### Fork wrong where Tessera is right (0)\nNone.\n\n",
        ),
        (
            "all groups, byte ordering and duplicates",
            "Run: selected versions",
            vec!["z only", "shared z edge", "shared z reason not named", "A only", "shared A edge", "shared A reason not named", "z only", "shared z edge", "shared z reason not named"],
            vec!["z fork", "shared z reason not named", "shared A edge", "A fork", "shared z edge", "shared A reason not named", "z fork", "shared A edge", "shared A reason not named"],
            "# Scorecards\n\nRun: selected versions\n\n",
            "\n### Tessera misses against the fork's\n\n\
             #### Tessera wrong where the fork is right (2)\n- A only\n- z only\n\n\
             #### Both wrong: reason not named (2)\n- shared A reason not named\n- shared z reason not named\n\n\
             #### Both wrong: edges (2)\n- shared A edge\n- shared z edge\n\n\
             #### Fork wrong where Tessera is right (2)\n- A fork\n- z fork\n\n",
        ),
    ] {
        let tessera = SideTotals { misses: tessera_misses.into_iter().map(str::to_owned).collect(), ..SideTotals::default() };
        let fork = SideTotals { misses: fork_misses.into_iter().map(str::to_owned).collect(), ..SideTotals::default() };
        let expected = format!("{prefix}{}{suffix}", render_scorecard("abc123", &tessera, &fork));
        assert_eq!(render_scorecard_text(run, "abc123", &tessera, &fork), expected, "{case}");
    }
}
