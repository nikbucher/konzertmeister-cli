# Use Case: List Replies

## Overview

**Use Case ID:** UC-008  
**Use Case Name:** List Replies  
**Primary Actor:** Association Admin  
**Secondary Actors:** Konzertmeister API  
**Goal:** View members' replies to an appointment to plan participation.  
**Trigger:** Admin wants to know who will take part in an appointment  
**Status:** Implemented  
**Requirements:** [FR-008, FR-017, FR-020, NFR-004, NFR-005, C-002, C-003](../requirements.md)

## Preconditions

- At least one association profile is configured (see UC-001).

## Main Success Scenario

1. Admin obtains an appointment ID from `km appointment list` and runs `km reply list APPOINTMENT_ID`.
2. System selects the association profile (default or via `--association`, see UC-001 BR-004).
3. System retrieves the replies for the appointment from the Konzertmeister API.
4. System displays the replies as JSON and exits successfully.

## Alternative Flows

### A1: Filter by Reply

**Trigger:** Admin supplies `--reply` (step 3)  
**Flow:**

1. System keeps only the retrieved replies with the selected value.
2. Use case continues at step 4.

### A2: Unknown Reply Value

**Trigger:** The Konzertmeister API returns a reply value the CLI does not recognize (step 3)  
**Flow:**

1. System shows the reply as `UNKNOWN` and keeps the other replies (BR-001).
2. Use case continues at step 4.

### A3: No Replies Match

**Trigger:** No reply remains after retrieval and the optional filter (step 3)  
**Flow:**

1. Use case continues at step 4 with an empty list.

### A4: Table Output

**Trigger:** Admin supplies `--format table` (step 4)  
**Flow:**

1. System displays the person's name, email, reply, comment, and reply time in a table and exits successfully.
2. Use case ends.

### A5: Association Unavailable

**Trigger:** The selected association profile does not exist, or no default is set (step 2)  
**Flow:**

1. System reports the missing profile and the available profile names.
2. System exits with code 1 (NFR-004).
3. Use case ends.

### A6: Appointment Unavailable or Service Error

**Trigger:** The appointment cannot be accessed, or the Konzertmeister API rejects the request or cannot be reached (step 3)  
**Flow:**

1. System reports the HTTP status code and API error message (NFR-005).
2. System exits with code 1 (NFR-004).
3. Use case ends.

### A7: Invalid Arguments

**Trigger:** Admin omits the appointment ID, supplies one that is not a number, or supplies a `--reply` or `--format` value outside its fixed set (step 1)  
**Flow:**

1. System reports the argument error and exits with code 2 (NFR-004).
2. Use case ends.

## Postconditions

### Success Postconditions

- The requested replies are displayed, an empty list when none match.
- No reply is changed.

### Failure Postconditions

- No partial reply list is displayed.

## Business Rules

### BR-001: Reply Values and Source

The CLI retrieves `/api/v4/att/m2m/{appId}`. Recognized values are `POSITIVE`, `MAYBE`, `NEGATIVE`, and `UNANSWERED`. Unrecognized values are shown as `UNKNOWN`; the original text is not shown.

### BR-002: Filtering and Display

`--reply` accepts one recognized value in lowercase. Filtering happens after retrieval. JSON is the default output; table output shows the reply time in the machine's local timezone when it can be converted.
