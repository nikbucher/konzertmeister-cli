# Use Case: Generate Shell Completions

## Overview

**Use Case ID:** UC-011  
**Use Case Name:** Generate Shell Completions  
**Primary Actor:** Association Admin  
**Goal:** Get a completion script so that the shell completes `km` commands, options, and fixed option values with the Tab key.  
**Trigger:** Admin sets up `km` in a shell and asks for Tab completion  
**Status:** Implemented  
**Requirements:** [FR-023, NFR-004](../requirements.md)

## Preconditions

- The CLI is installed.

## Main Success Scenario

1. Admin runs `km completions <shell>` for bash, zsh, fish, elvish, or powershell.
2. System prints the completion script for that shell and exits successfully.
3. Admin saves the script where the shell loads completions (see README) and restarts the shell.

## Alternative Flows

### A1: Unsupported Shell

**Trigger:** Admin names no shell or a shell that is not supported (step 1)  
**Flow:**

1. System reports the supported shells as an argument error and exits with code 2 (see NFR-004).
2. Use case ends.

## Postconditions

### Success Postconditions

- The completion script is printed to standard output.
- Once the shell has loaded the script, Tab completes the commands, options, and option values that BR-001 names.
- No configuration or association data is read or changed.

### Failure Postconditions

- No script is printed.
- No configuration or association data is changed.

## Business Rules

### BR-001: Completion Scope

The script completes commands, subcommands, and option names, and the values of every option with a fixed set of values: `--format`, `--sort`, `--reply`, and the shell of `km completions`. Values that depend on the configuration or the association — profile names for `--association`, appointment IDs, email addresses — are not completed.

### BR-002: No Association Required

The script is generated without an association profile, API key, or network access.
