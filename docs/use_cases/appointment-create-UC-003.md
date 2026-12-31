# Use Case: Create Appointment

## Overview

**Use Case ID:** UC-003  
**Use Case Name:** Create Appointment  
**Primary Actor:** Association Admin  
**Secondary Actors:** Konzertmeister API  
**Goal:** Create an appointment from a template by providing a datetime so that the CLI resolves the timezone automatically  
**Trigger:** Admin wants to schedule a new appointment from a template  
**Status:** Implemented  
**Requirements:** [FR-006, NFR-004, NFR-005, C-003](../requirements.md)

## Preconditions

- At least one association profile is configured (see UC-001)
- The admin knows the external ID of the appointment template (from the Konzertmeister web UI)

## Main Success Scenario

1. Admin runs `km appointment create --template <ext-id> --start "2026-06-15T19:30:00"`.
2. System resolves the association profile (default or via `--association`, see UC-001 BR-004).
3. System reads the creator email from the profile (BR-003).
4. System interprets the naive datetime in the local machine timezone and converts it to a zoned datetime (BR-001).
5. System requests the creation of the appointment from the Konzertmeister API with the template ID, zoned datetime, and creator email.
6. System receives the created appointment from the Konzertmeister API.
7. System outputs the created appointment as JSON to stdout.

## Alternative Flows

### A1: Zoned Datetime Provided

**Trigger:** Admin supplies a datetime with a timezone offset or `Z` suffix (step 4)
**Flow:**

1. System keeps the datetime unchanged.
2. Use case continues at step 5.

### A2: Invalid Start Datetime

**Trigger:** `--start` is only a date, cannot be read as a datetime, or names an ambiguous or nonexistent local time (step 4)
**Flow:**

1. System reports that a full datetime is required, or that an explicit offset is required, and gives an example.
2. System exits with code 1 (NFR-004).
3. Use case ends.

### A3: Override Name

**Trigger:** Admin supplies `--name` (step 5)
**Flow:**

1. System requests the creation with the supplied name as the appointment name.
2. Use case continues at step 6.

### A4: Override Description

**Trigger:** Admin supplies `--description` (step 5)
**Flow:**

1. System requests the creation with the supplied description.
2. Use case continues at step 6.

### A5: Dry Run

**Trigger:** Admin supplies `--dry-run` (step 5)
**Flow:**

1. System outputs the request it would send as JSON to stdout instead of sending it (BR-004).
2. System exits with code 0.
3. Use case ends.

### A6: Creator Email Not Configured

**Trigger:** The resolved profile has no creator email (step 3)
**Flow:**

1. System displays an error: "Creator email not configured for profile '<name>'. Run 'km config set <name>' to add it."
2. System exits with code 1 (NFR-004).
3. Use case ends.

### A7: Association Not Found

**Trigger:** Supplied `--association` does not match any configured profile (step 2)
**Flow:**

1. System displays an error: "Profile '<name>' not found." and lists the available profiles.
2. System exits with code 1 (NFR-004).
3. Use case ends.

### A8: No Association Configured

**Trigger:** No default is set and no `--association` is supplied (step 2)
**Flow:**

1. System displays an error: "No association specified. Use --association or set a default with 'km config default'." and lists the available profiles, if any.
2. System exits with code 1 (NFR-004).
3. Use case ends.

### A9: API Error

**Trigger:** The Konzertmeister API rejects the request or cannot be reached (step 6)
**Flow:**

1. System displays an error message including the HTTP status code and API error message (NFR-005).
2. System exits with code 1 (NFR-004).
3. Use case ends.

### A10: Missing Required Flags

**Trigger:** Admin omits `--template` or `--start` (step 1)
**Flow:**

1. System reports the missing flag as an argument error.
2. System exits with code 2 (NFR-004).
3. Use case ends.

## Postconditions

### Success Postconditions

- The appointment is created in Konzertmeister, or with `--dry-run` the request is shown and nothing is created
- The created appointment is output as JSON to stdout
- Exit code is 0

### Failure Postconditions

- The CLI does not report an appointment as created that the Konzertmeister API has not returned

## Business Rules

### BR-001: Naive Datetime Timezone Resolution

`--start` accepts three formats:

- **Naive datetime** (`2026-06-15T19:30:00`): interpreted in the local machine timezone, converted to a zoned datetime.
- **UTC datetime** (`2026-06-15T17:30:00Z`): passed through unchanged.
- **Zoned datetime** (`2026-06-15T19:30:00+02:00`): passed through unchanged.

A date without a time, an unreadable value, and an ambiguous or nonexistent local time are rejected; for the latter two the admin must provide an explicit offset.

### BR-002: Template External ID

The `--template` value is the external ID of an appointment template as shown in the Konzertmeister web UI. The CLI passes it to the Konzertmeister API without validation.

### BR-003: Creator Email Source

The creator email is always read from the association profile configuration. There is no command-line override.

### BR-004: Dry Run Output

`--dry-run` outputs the resolved request as JSON to stdout without sending it. This lets the admin verify the timezone conversion and parameter resolution before creating an appointment.
