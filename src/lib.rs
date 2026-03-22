use std::error::Error;
use std::{env, fmt, fs};

use thiserror::Error;

/// Config holds the main parameters required by the program
///
/// re is the regular expression to look for and path is where to look for it
#[derive(Debug)]
pub struct Config {
    pub re: String,
    pub path: String,
    pub ignore_case: bool,
}

#[derive(Debug, Error)]
pub enum ConfigErr {
    #[error("Not found.")]
    NotFound,

    #[error("Pattern error.")]
    PatternError,
}

#[derive(Debug)]
pub struct ConfigError {
    message: String,
}

impl Error for ConfigError {}

impl ConfigError {
    fn new(message: &str) -> Self {
        ConfigError {
            message: message.to_string(),
        }
    }

    fn into(self) -> Box<ConfigError> {
        Box::new(self)
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Config Error: {}", self.message)
    }
}

impl Config {
    /// Create a Config object with the regular expression and the path to look for.
    ///
    /// new() will read the arguments passed to the cli
    /// and will return the 1st position as the regular expression and the 2nd
    /// position as the path to where look for.
    pub fn build(args: &[String]) -> Result<Config, String> {
        if args.len() < 3 {
            return Err(String::from("Error. not enough arguments"));
        }

        let re = args[1].clone();
        let path = args[2].clone();
        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(Config { re, path, ignore_case })
    }
}

/// run will try to read the file or else return a pointer to an error.
pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let content = fs::read_to_string(config.path)?;

    let results = if config.ignore_case {
        search_no_case_sensitive(&config.re, &content)
    } else {
        search(&config.re, &content)
    };

    if results.len() == 0 {
        return Err(ConfigError::new("No match").into());
    }

    for line in results {
        println!("{line}");
    }

    Ok(())
}

/// search will search for the word "query" in the text "content"
pub fn search<'a>(query: &str, content: &'a str) -> Vec<&'a str> {
    let mut results = vec![];

    for line in content.lines() {
        if line.contains(query) {
            results.push(line);
        }
    }

    results
}

/// search_no_case_sensitive will search for the word "query" in the text "content"
pub fn search_no_case_sensitive<'a>(query: &str, content: &'a str) -> Vec<&'a str> {
    let mut results = vec![];

    for line in content.lines() {
        if line.to_lowercase().contains(&query.to_lowercase()) {
            results.push(line);
        }
    }

    results
}
