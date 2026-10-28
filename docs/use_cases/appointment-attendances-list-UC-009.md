# Use Case: List Attendances

## Overview

**Use Case ID:** UC-009  
**Use Case Name:** List Attendances  
**Primary Actor:** Association Admin  
**Secondary Actors:** Konzertmeister API  
**Goal:** View recorded actual attendance for an appointment to review participation.  
**Trigger:** Admin wants to review who attended an appointment  
**Status:** Implemented  
**Requirements:** [FR-008, FR-018, FR-021, NFR-004, NFR-005, C-002, C-003](../requirements.md)

## Preconditions

- At least one association profile is configured (see UC-001).

## Main Success Scenario

1. Admin obtains an appointment ID from `km appointment list` and runs `km attendance list APPOINTMENT_ID`.
2. System selects the association profile (default or via `--association`, see UC-001 BR-004).
3. System retrieves the recorded attendance for the appointment from the Konzertmeister API.
4. System displays the attendance records as JSON and exits successfully.

## Alternative Flows

### A1: Show Present Members

**Trigger:** Admin supplies `--attending` (step 3)  
**Flow:**

1. System keeps only the retrieved records marked as attending (BR-002).
2. Use case continues at step 4.

### A2: Show Absent Members

**Trigger:** Admin supplies `--absent` (step 3)  
**Flow:**

1. System keeps only the retrieved records marked as absent (BR-002).
2. Use case continues at step 4.

### A3: No Attendance Matches

**Trigger:** No record remains after retrieval and the optional filter (step 3)  
**Flow:**

1. Use case continues at step 4 with an empty list.

### A4: Table Output

**Trigger:** Admin supplies `--format table` (step 4)  
**Flow:**

1. System displays the person's name, email, attendance state, and comment in a table and exits successfully.
2. Use case ends.

### A5: Conflicting Filters

**Trigger:** Admin supplies both `--attending` and `--absent` (step 1)  
**Flow:**

1. System reports that the two filters conflict as an argument error and exits with code 2 (NFR-004).
2. Use case ends.

### A6: Association Unavailable

**Trigger:** The selected association profile does not exist, or no default is set (step 2)  
**Flow:**

1. System reports the missing profile and the available profile names.
2. System exits with code 1 (NFR-004).
3. Use case ends.

### A7: Appointment Unavailable or Service Error

**Trigger:** The appointment cannot be accessed, or the Konzertmeister API rejects the request or cannot be reached (step 3)  
**Flow:**

1. System reports the HTTP status code and API error message (NFR-005).
2. System exits with code 1 (NFR-004).
3. Use case ends.

### A8: Invalid Arguments

**Trigger:** Admin omits the appointment ID, supplies one that is not a number, or supplies a `--format` value other than `json` or `table` (step 1)  
**Flow:**

1. System reports the argument error and exits with code 2 (NFR-004).
2. Use case ends.

## Postconditions

### Success Postconditions

- The requested attendance records are displayed, an empty list when none match.
- No attendance record is changed.

### Failure Postconditions

- No partial attendance list is displayed.

## Business Rules

### BR-001: Attendance Source

The CLI retrieves actual attendance from `/api/v2/attreal/m2m/{appId}` (C-002). The version 2 path differs from the appointment and reply paths.

### BR-002: Filter Semantics

`--attending` keeps only records with `attending: true`; `--absent` keeps only `attending: false`. Missing attendance values match neither filter. The two options are mutually exclusive. JSON is the default output.
