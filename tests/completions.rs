#![allow(clippy::unwrap_used, reason = "unwrap() OK inside tests")]

mod support;
use support::*;

fn completion_script(shell: &str) -> String {
    let output = memy_cmd(None, None, &["completions", shell], vec![]);
    assert!(
        output.status.success(),
        "completions {shell} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("Invalid UTF-8 in completion script")
}

#[test]
fn completions_omit_hidden_subcommands() {
    let bash = completion_script("bash");
    let bash_opts = bash
        .lines()
        .find(|line| line.contains("opts=") && line.contains("note") && line.contains("list"))
        .expect("bash completion should list top-level subcommands");
    assert!(
        bash_opts.contains(" ls ") || bash_opts.contains(" ls"),
        "visible alias ls should remain in bash completions: {bash_opts}"
    );
    assert!(
        !bash_opts
            .split_whitespace()
            .any(|word| word == "z" || word == "open"),
        "hidden subcommands should not be offered by bash completions: {bash_opts}"
    );

    let fish = completion_script("fish");
    assert!(
        fish.contains("-a \"ls\""),
        "visible alias ls should remain in fish completions"
    );
    assert!(
        !fish.contains("-a \"z\""),
        "hidden subcommand z should not be offered by fish completions"
    );
    assert!(
        !fish.contains("-a \"open\""),
        "hidden subcommand open should not be offered by fish completions"
    );

    let zsh = completion_script("zsh");
    assert!(
        zsh.contains("'list:List paths by frecency score'"),
        "visible subcommand list should remain in zsh completions"
    );
    assert!(
        !zsh.contains("'z:"),
        "hidden subcommand z should not be offered by zsh completions"
    );
    assert!(
        !zsh.contains("'open:"),
        "hidden subcommand open should not be offered by zsh completions"
    );
}
