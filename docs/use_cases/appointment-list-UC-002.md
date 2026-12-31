# Use Case: List Appointments

## Overview

**Use Case ID:** UC-002  
**Use Case Name:** List Appointments  
**Primary Actor:** Association Admin  
**Secondary Actors:** Konzertmeister API  
**Goal:** List upcoming appointments so that the admin can verify that all data is correct  
**Trigger:** Admin wants to review the association's appointments  
**Status:** Implemented  
**Requirements:** [FR-003, FR-004, FR-005, FR-008, FR-009, FR-010, FR-011, FR-013, NFR-004, NFR-005, C-003](../requirements.md)

## Preconditions

- At least one association profile is configured (see UC-001)

## Main Success Scenario

1. Admin runs `km appointment list`.
2. System resolves the association profile (default or via `--association`, see UC-001 BR-004).
3. System requests the upcoming appointments from the Konzertmeister API (BR-001).
4. System receives the list of upcoming appointments.
5. System converts all datetimes to each appointment's local timezone (BR-004).
6. System outputs the appointments as JSON to stdout.

## Alternative Flows

### A1: Filter by Date Range

**Trigger:** Admin supplies `--from`, `--to`, or both (step 3)
**Flow:**

1. System normalizes the supplied dates (BR-005).
2. System requests the appointments in that date range instead of the upcoming ones.
3. Use case continues at step 4.

### A2: Filter by Type, Status, or Tags

**Trigger:** Admin supplies `--type`, `--active`, `--cancelled`, `--published`, `--unpublished`, or `--tag` (step 3)
**Flow:**

1. System requests only the appointments that match the supplied filters (BR-006).
2. Use case continues at step 4.

### A3: Sort Results

**Trigger:** Admin supplies `--sort startdate` or `--sort deadline` (step 3)
**Flow:**

1. System requests the appointments in the chosen order.
2. Use case continues at step 4.

### A4: Explicit Page Selection

**Trigger:** Admin supplies `--page <n>` (step 3)
**Flow:**

1. System requests only the given page and fetches no further page (BR-003).
2. Use case continues at step 4.

### A5: Multiple Pages of Results

**Trigger:** The Konzertmeister API returns a full page of 10 results and no page was selected (step 4)
**Flow:**

1. System fetches the next page.
2. System repeats until a page with fewer than 10 results is returned.
3. System merges all pages into a single result set.
4. Use case continues at step 5.

### A6: No Appointments Found

**Trigger:** The Konzertmeister API returns an empty list (step 4)
**Flow:**

1. Use case continues at step 6 with an empty result.

### A7: UTC Output

**Trigger:** Admin supplies `--utc` (step 5)
**Flow:**

1. System keeps all datetimes in ISO 8601 UTC.
2. Use case continues at step 6.

### A8: Table Output

**Trigger:** Admin supplies `--format table` (step 6)
**Flow:**

1. System outputs the appointments as a table with the columns id, name, start, end, location, remind deadline, status deadline, active, and tags.
2. Use case ends.

### A9: Association Not Found

**Trigger:** Supplied `--association` does not match any configured profile (step 2)
**Flow:**

1. System displays an error: "Profile '<name>' not found." and lists the available profiles.
2. System exits with code 1 (NFR-004).
3. Use case ends.

### A10: No Association Configured

**Trigger:** No default is set and no `--association` is supplied (step 2)
**Flow:**

1. System displays an error: "No association specified. Use --association or set a default with 'km config default'." and lists the available profiles, if any.
2. System exits with code 1 (NFR-004).
3. Use case ends.

### A11: API Error

**Trigger:** The Konzertmeister API rejects the request or cannot be reached (step 4)
**Flow:**

1. System displays an error message including the HTTP status code and API error message (NFR-005).
2. System exits with code 1 (NFR-004).
3. Use case ends.

### A12: Invalid Arguments

**Trigger:** Admin supplies an unknown option, an option value outside its fixed set, e.g. for `--sort` or `--format`, or both `--published` and `--unpublished` (step 1)
**Flow:**

1. System reports the argument error and exits with code 2 (NFR-004).
2. Use case ends.

### A13: Unreadable Date

**Trigger:** `--from` or `--to` has none of the formats of BR-005 or names a date that does not exist (step 3)
**Flow:**

1. System reports the invalid value with an example of a valid one, before any request is sent.
2. System exits with code 1 (NFR-004).
3. Use case ends.

## Postconditions

### Success Postconditions

- Appointments are displayed to stdout in the requested format (JSON or table), an empty list when none match
- Datetimes are shown in each appointment's local timezone, or in UTC with `--utc`
- Exit code is 0

### Failure Postconditions

- No partial output is written to stdout

## Business Rules

### BR-001: Default Date Mode

When neither `--from` nor `--to` is supplied, the CLI requests the upcoming appointments (`dateMode: UPCOMING`, from today onwards). With `--from` or `--to` it requests a date range (`dateMode: FROM_DATE`).

### BR-002: Output Format Default

JSON is the default output format. Table output requires `--format table`.

### BR-003: Auto-Pagination

By default, the CLI fetches all pages and merges them. When `--page` is supplied, only that single page is returned.

### BR-004: Timezone Display Default

Datetimes are displayed in each appointment's local timezone by default. The `--utc` flag overrides this to show raw UTC.

### BR-005: Date Input Normalization

`--from` and `--to` are interpreted in UTC, not in the machine's local timezone. This differs from the datetimes given when creating an appointment (UC-003 BR-001) or setting a member's date-time data field (UC-006 BR-002), which are interpreted in local time. The options accept three formats:

- **Date** (`2026-01-01`): expanded to `2026-01-01T00:00:00Z` for `--from`, `2026-01-01T23:59:59Z` for `--to`.
- **Naive datetime** (`2026-01-01T14:00:00`): treated as UTC, `Z` is appended.
- **Full datetime** (`2026-01-01T14:00:00Z`, `2026-01-01T14:00:00+02:00`): passed through unchanged.

A value in none of these formats, or a date or time that does not exist (`2026-02-30`, `2026-01-01T25:00:00`), is rejected before any request is sent.

### BR-006: Appointment Filters

- `--type` takes an appointment type ID and can be repeated; without it, appointments of every type are listed.
- `--active` keeps active appointments, `--cancelled` keeps cancelled ones; with both, appointments of either status are listed.
- `--published` keeps published appointments, `--unpublished` keeps unpublished ones. The two options are mutually exclusive.
- `--tag` takes a tag name and can be repeated. The tags are passed to the Konzertmeister API, which decides how several tags are combined.
