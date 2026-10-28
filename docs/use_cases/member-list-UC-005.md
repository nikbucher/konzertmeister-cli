# Use Case: List Members

## Overview

**Use Case ID:** UC-005  
**Use Case Name:** List Members  
**Primary Actor:** Association Admin  
**Secondary Actors:** Konzertmeister API  
**Goal:** View the association roster, including member details and data fields, to check current records.  
**Trigger:** Admin wants to check the association's member records  
**Status:** Implemented  
**Requirements:** [FR-008, FR-014, FR-019, NFR-004, NFR-005, C-003](../requirements.md)

## Preconditions

- At least one association profile is configured (see UC-001).

## Main Success Scenario

1. Admin runs `km member list`.
2. System selects the default association profile.
3. System retrieves the association's members and their data fields from the Konzertmeister API.
4. System displays the members as JSON and exits successfully.

## Alternative Flows

### A1: Select Association

**Trigger:** Admin supplies `--association` (step 2)  
**Flow:**

1. System selects the named association profile.
2. Use case continues at step 3.

### A2: Filter by Email

**Trigger:** Admin supplies `--mail` (step 3)  
**Flow:**

1. System keeps the retrieved members whose email matches the supplied address, ignoring case.
2. Use case continues at step 4.

### A3: No Members Match

**Trigger:** The roster or the filtered result is empty (step 3)  
**Flow:**

1. Use case continues at step 4 with an empty list.

### A4: Table Output

**Trigger:** Admin supplies `--format table` (step 4)  
**Flow:**

1. System displays each member's name, email, and mobile phone in a table and exits successfully.
2. Use case ends.

### A5: Association Unavailable

**Trigger:** The selected association profile does not exist, or no default is set (step 2)  
**Flow:**

1. System reports the missing profile and the available profile names.
2. System exits with code 1 (NFR-004).
3. Use case ends.

### A6: Service Error

**Trigger:** The Konzertmeister API rejects the request or cannot be reached (step 3)  
**Flow:**

1. System reports the HTTP status code and API error message (NFR-005).
2. System exits with code 1 (NFR-004).
3. Use case ends.

### A7: Invalid Arguments

**Trigger:** Admin supplies an unknown option or a `--format` value other than `json` or `table` (step 1)  
**Flow:**

1. System reports the argument error and exits with code 2 (NFR-004).
2. Use case ends.

## Postconditions

### Success Postconditions

- The requested member list is displayed, an empty list when nothing matches.
- No member record is changed.

### Failure Postconditions

- No partial member list is displayed.

## Business Rules

### BR-001: Member List Source

The CLI retrieves the complete association roster from `/api/v4/org/m2m/members`. Email filtering is applied to the returned list.

### BR-002: Output Format

JSON is the default and includes member data fields. Table output shows name, email, and mobile phone. A missing field displays as empty in the table.
