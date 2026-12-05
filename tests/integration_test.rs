use ccsv::CCSV;

use crate::common::{args, read_drop_buffer, redirect_stderr, redirect_stdout};

mod common;

// https://rust-cli.github.io/book/tutorial/testing.html
#[test]
fn test_no_args() {
    let stdout = redirect_stdout();
    let stderr = redirect_stderr();

    let error = CCSV::new(args(&["target/debug/ccsv"])).run().unwrap_err();

    let out = read_drop_buffer(stdout);
    let err = read_drop_buffer(stderr);
    println!("\nstdout:\n{}", out);
    println!("stderr:\n{}", err);
    println!("error: \n{}", error.to_string());

    assert!(out.is_empty());
    assert!(err.is_empty());
    assert!(
        error
            .to_string()
            .contains("error: the following required arguments were not provided:")
    );

    // assert!(error.contains("error: the following required arguments were not provided:"));
}

#[test]
fn test_flag_help() {
    let stdout = redirect_stdout();
    let stderr = redirect_stderr();

    assert!(
        CCSV::new(args(&["target/debug/ccsv", "--help"]))
            .run()
            .is_ok()
    );

    let out = read_drop_buffer(stdout);
    let err = read_drop_buffer(stderr);
    println!("\nstdout:\n{}", out);
    println!("stderr:\n{}", err);

    assert!(out.contains("-h"));
    assert!(out.contains("--help"));
    assert!(out.contains("Configuration guide"));

    assert!(err.is_empty());
}

#[test]
fn test_flag_h() {
    let stdout = redirect_stdout();
    let stderr = redirect_stderr();

    assert!(CCSV::new(args(&["target/debug/ccsv", "-h"])).run().is_ok());

    let out = read_drop_buffer(stdout);
    let err = read_drop_buffer(stderr);
    println!("\nstdout:\n{}", out);
    println!("stderr:\n{}", err);

    assert!(out.contains("-h"));
    assert!(out.contains("--help"));
    assert!(!out.contains("Configuration guide"));

    assert!(err.is_empty());
}

#[test]
fn test_flag_version() {
    let stdout = redirect_stdout();
    let stderr = redirect_stderr();

    assert!(
        CCSV::new(args(&["target/debug/ccsv", "--version"]))
            .run()
            .is_ok()
    );

    let out = read_drop_buffer(stdout);
    let err = read_drop_buffer(stderr);
    println!("\nstdout:\n{}", out);
    println!("stderr:\n{}", err);

    assert!(out.contains(env!("CARGO_PKG_VERSION")));
    assert!(err.is_empty());
}

#[test]
fn test_subcommand_version() {
    let stdout = redirect_stdout();
    let stderr = redirect_stderr();

    assert!(
        CCSV::new(args(&["target/debug/ccsv", ".", "version"]))
            .run()
            .is_err()
    );

    let out = read_drop_buffer(stdout);
    let err = read_drop_buffer(stderr);

    assert!(out.is_empty());
    assert!(err.is_empty());
}

#[test]
fn test_subcommand_log() {
    let stdout = redirect_stdout();
    let stderr = redirect_stderr();

    assert!(
        CCSV::new(args(&["target/debug/ccsv", ".", "log"]))
            .run()
            .is_err()
    );

    let out = read_drop_buffer(stdout);
    let err = read_drop_buffer(stderr);

    assert!(out.is_empty());
    assert!(err.is_empty());
}

#[test]
fn test_subcommand_examples() {
    let stdout = redirect_stdout();
    let stderr = redirect_stderr();

    assert!(
        CCSV::new(args(&["target/debug/ccsv", ".", "examples"]))
            .run()
            .is_ok()
    );

    let out = read_drop_buffer(stdout);
    let err = read_drop_buffer(stderr);

    assert!(out.contains("rust"));
    assert!(err.is_empty());
}

#[test]
fn test_subcommand_examples_php_is_not_recognized() {
    assert!(
        CCSV::new(args(&["target/debug/ccsv", ".", "examples", "php"]))
            .run()
            .is_err()
    );
}

#[test]
fn test_subcommand_examples_rust_toml() {
    let stdout = redirect_stdout();
    let stderr = redirect_stderr();

    assert!(
        CCSV::new(args(&["target/debug/ccsv", ".", "examples", "rust"]))
            .run()
            .is_ok()
    );

    let out = read_drop_buffer(stdout);
    let err = read_drop_buffer(stderr);

    assert!(out.contains("[[default]]"));
    assert!(out.contains("Cargo.toml"));
    assert!(err.is_empty());
}

#[test]
fn test_subcommand_examples_rust_yaml() {
    let stdout = redirect_stdout();
    let stderr = redirect_stderr();

    assert!(
        CCSV::new(args(&[
            "target/debug/ccsv",
            ".",
            "examples",
            "rust",
            "--yaml"
        ]))
        .run()
        .is_ok()
    );

    let out = read_drop_buffer(stdout);
    let err = read_drop_buffer(stderr);
    assert!(out.contains("default:"));
    assert!(err.is_empty());
}

#[test]
fn test_subcommand_examples_rust_json() {
    let stdout = redirect_stdout();
    let stderr = redirect_stderr();

    assert!(
        CCSV::new(args(&[
            "target/debug/ccsv",
            ".",
            "examples",
            "rust",
            "--json"
        ]))
        .run()
        .is_ok()
    );

    let out = read_drop_buffer(stdout);
    let err = read_drop_buffer(stderr);
    assert!(out.contains("\"default\""));
    assert!(err.is_empty());
}

#[test]
fn test_subcommand_examples_output_formats_are_exclusive() {
    assert!(
        CCSV::new(args(&[
            "target/debug/ccsv",
            ".",
            "examples",
            "rust",
            "--yaml",
            "--json",
        ]))
        .run()
        .is_err()
    );
}

#[test]
fn test_subcommand_config_toml() {
    let stdout = redirect_stdout();
    let stderr = redirect_stderr();

    assert!(
        CCSV::new(args(&["target/debug/cc2sv", ".", "config"]))
            .run()
            .is_ok()
    );

    let out = read_drop_buffer(stdout);
    let err = read_drop_buffer(stderr);

    assert!(out.contains("[[default]]"));
    assert!(err.is_empty());
}

#[test]
fn test_subcommand_config_yaml() {
    let stdout = redirect_stdout();
    let stderr = redirect_stderr();

    assert!(
        CCSV::new(args(&["target/debug/ccsv", ".", "config", "--yaml"]))
            .run()
            .is_ok()
    );

    let out = read_drop_buffer(stdout);
    let err = read_drop_buffer(stderr);
    assert!(out.contains("default:"));
    assert!(err.is_empty());
}

#[test]
fn test_subcommand_config_json() {
    let stdout = redirect_stdout();
    let stderr = redirect_stderr();

    assert!(
        CCSV::new(args(&["target/debug/ccsv", ".", "config", "--json"]))
            .run()
            .is_ok()
    );

    let out = read_drop_buffer(stdout);
    let err = read_drop_buffer(stderr);
    assert!(out.contains("\"default\""));
    assert!(err.is_empty());
}

#[test]
fn test_subcommand_config_output_formats_are_exclusive() {
    assert!(
        CCSV::new(args(&[
            "target/debug/ccsv",
            ".",
            "config",
            "--toml",
            "--yaml",
        ]))
        .run()
        .is_err()
    );
}

#[test]
fn test_subcommand_config_source_flags_are_exclusive() {
    assert!(
        CCSV::new(args(&[
            "target/debug/ccsv",
            ".",
            "config",
            "--default",
            "--repo",
        ]))
        .run()
        .is_err()
    );
}

#[test]
fn test_subcommand_config_flags_are_listed_in_order() {
    let stdout = redirect_stdout();
    let stderr = redirect_stderr();

    assert!(
        CCSV::new(args(&["target/debug/ccsv", ".", "config", "--help"]))
            .run()
            .is_ok()
    );

    let out = read_drop_buffer(stdout);
    let err = read_drop_buffer(stderr);
    let flags = ["--default", "--repo", "--local", "--env", "--file", "--cli"];
    let positions: Vec<_> = flags.iter().map(|flag| out.find(flag).unwrap()).collect();

    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(err.is_empty());
}

#[test]
#[ignore = "not implemented"]
fn test_config_option_accepts_relative_path() {
    let stdout = redirect_stdout();
    let stderr = redirect_stderr();

    assert!(
        CCSV::new(args(&[
            "target/debug/ccsv",
            ".",
            "--config",
            "relative.yaml",
        ]))
        .run()
        .is_ok()
    );

    let out = read_drop_buffer(stdout);
    let err = read_drop_buffer(stderr);
    assert!(out.is_empty());
    assert!(err.is_empty());
}

#[test]
#[ignore = "not implemented"]
fn test_config_option_accepts_absolute_path() {
    let stdout = redirect_stdout();
    let stderr = redirect_stderr();
    let absolute_config = std::env::temp_dir().join("cc2sv-config.yaml");

    assert!(
        CCSV::new(args(&[
            "target/debug/ccsv",
            ".",
            "--config",
            absolute_config.to_str().unwrap(),
        ]))
        .run()
        .is_ok()
    );

    let out = read_drop_buffer(stdout);
    let err = read_drop_buffer(stderr);
    assert!(out.is_empty());
    assert!(err.is_empty());
}

#[test]
fn test_config_option_cannot_be_repeated() {
    assert!(
        CCSV::new(args(&[
            "target/debug/ccsv",
            ".",
            "--config",
            "first.yaml",
            "--config",
            "second.yaml",
        ]))
        .run()
        .is_err()
    );
}

#[test]
#[ignore = "config not implemented"]
fn test_option_c_accepts_repeated_key_value_pairs() {
    let stdout = redirect_stdout();
    let stderr = redirect_stderr();

    assert!(
        CCSV::new(args(&[
            "target/debug/ccsv",
            ".",
            "-c",
            "first=value",
            "-c",
            "second=value=with=equals",
        ]))
        .run()
        .is_ok()
    );

    let out = read_drop_buffer(stdout);
    let err = read_drop_buffer(stderr);
    assert!(out.is_empty());
    assert!(err.is_empty());
}

#[test]
fn test_option_c_requires_key_value_pair() {
    assert!(
        CCSV::new(args(&["target/debug/ccsv", ".", "-c", "missing-equals"]))
            .run()
            .is_err()
    );
}

#[test]
fn test_subcommand_validate() {
    let stdout = redirect_stdout();
    let stderr = redirect_stderr();

    assert!(
        CCSV::new(args(&[
            "target/debug/ccsv",
            ".",
            "validate",
            "feat: Validate commit message"
        ]))
        .run()
        .is_err()
    );

    let out = read_drop_buffer(stdout);
    let err = read_drop_buffer(stderr);

    assert!(out.is_empty());
    assert!(err.is_empty());
}

#[test]
fn test_subcommand_validate_requires_positional_argument() {
    let error = CCSV::new(args(&["target/debug/ccsv", ".", "validate"]))
        .run()
        .unwrap_err();

    assert!(error.to_string().contains("<FILEPATH_OR_MESSAGE>"));
}

#[test]
fn test_subcommand_validate_accepts_file_path() {
    assert!(
        CCSV::new(args(&["target/debug/ccsv", ".", "validate", "commit.txt",]))
            .run()
            .is_err()
    );
}

#[test]
fn test_flag_debug() {
    let initial_workdir = std::env::current_dir().unwrap();
    let stdout = redirect_stdout();
    let stderr = redirect_stderr();

    assert!(
        CCSV::new(args(&["target/debug/ccsv", "./target", "--debug"]))
            .run()
            .is_ok()
    );

    let out = read_drop_buffer(stdout);
    let err = read_drop_buffer(stderr);
    println!("\nstdout:\n{}", out);
    println!("stderr:\n{}", err);

    assert!(std::env::current_dir().unwrap() == initial_workdir);
    assert!(out.contains("target"));
    assert!(out.contains(initial_workdir.to_string_lossy().as_ref()));
    assert!(out.matches("Working directory changed to").count() == 2);
    assert!(err.is_empty());
}

#[test]
#[ignore = "version and changelog not implemented"]
fn test_flag_dry_run() {
    let stdout = redirect_stdout();
    let stderr = redirect_stderr();

    assert!(
        CCSV::new(args(&[
            "target/debug/ccsv",
            ".",
            "--dry-run",
            "version",
            "--log"
        ]))
        .run()
        .is_ok()
    );

    let out = read_drop_buffer(stdout);
    let err = read_drop_buffer(stderr);
    assert!(!out.is_empty());
    assert!(err.is_empty());
}

#[test]
fn test_workdir_is_changed_and_restored() {
    let initial_workdir = std::env::current_dir().unwrap();
    let stdout = redirect_stdout();
    let stderr = redirect_stderr();

    assert!(
        CCSV::new(args(&["target/debug/ccsv", "./target", "-d"]))
            .run()
            .is_ok()
    );

    let out = read_drop_buffer(stdout);
    let err = read_drop_buffer(stderr);
    println!("\nstdout:\n{}", out);
    println!("stderr:\n{}", err);

    assert!(std::env::current_dir().unwrap() == initial_workdir);
    assert!(out.contains("target"));
    assert!(out.contains(initial_workdir.to_string_lossy().as_ref()));
    assert!(out.matches("Working directory changed to").count() == 2);
    assert!(err.is_empty());
}

#[test]
fn test_workdir_messages_hidden_without_debug() {
    let initial_workdir = std::env::current_dir().unwrap();
    let stdout = redirect_stdout();
    let stderr = redirect_stderr();

    assert!(
        CCSV::new(args(&["target/debug/ccsv", "./target"]))
            .run()
            .is_ok()
    );

    let out = read_drop_buffer(stdout);
    let err = read_drop_buffer(stderr);

    assert!(out.is_empty());
    assert!(err.is_empty());

    assert_eq!(std::env::current_dir().unwrap(), initial_workdir);
    assert!(std::env::set_current_dir(initial_workdir).is_ok());
}

#[test]
fn test_workdir_does_not_exist() {
    let initial_workdir = std::env::current_dir().unwrap();
    let stdout = redirect_stdout();
    let stderr = redirect_stderr();

    let error = CCSV::new(args(&["target/debug/ccsv", "./does-not-exist", "-d"]))
        .run()
        .unwrap_err();

    let out = read_drop_buffer(stdout);
    let err = read_drop_buffer(stderr);
    println!("\nstdout:\n{}", out);
    println!("stderr:\n{}", err);
    println!("error: \n{}", error.to_string());

    let absolute_workdir = initial_workdir.join("does-not-exist");
    assert!(out.is_empty());
    assert!(err.is_empty());
    assert!(error.to_string().contains(&format!(
        "Workdir does not exist: {}",
        absolute_workdir.display()
    )));

    assert_eq!(std::env::current_dir().unwrap(), initial_workdir);
    assert!(std::env::set_current_dir(initial_workdir).is_ok());
}
