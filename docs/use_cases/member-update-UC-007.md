# Use Case: Update Member

## Overview

**Use Case ID:** UC-007  
**Use Case Name:** Update Member  
**Primary Actor:** Association Admin  
**Secondary Actors:** Konzertmeister API  
**Goal:** Change a member's details or data fields using their email address.  
**Trigger:** A member's details or data fields change  
**Status:** Implemented  
**Requirements:** [FR-016, NFR-004, NFR-005, C-003](../requirements.md)

## Preconditions

- An association profile with an API key is configured for a live request (see UC-001).
- The admin is authorized to update members of the association.
- The admin knows the member's email address.

## Main Success Scenario

1. Admin runs `km member update --mail person@example.com` with at least one changed detail or data field.
2. System checks that a change was supplied and validates the supplied values.
3. System selects the association profile and requests the member update from the Konzertmeister API.
4. System confirms the update and exits successfully.

## Alternative Flows

### A1: Change Data Fields

**Trigger:** Admin supplies one or more `--prop-*` values (step 3)  
**Flow:**

1. System sends each validated value with its data field's external ID in the request (UC-006 BR-002).
2. Use case continues at step 4.

### A2: Preview Request

**Trigger:** Admin supplies `--dry-run` (step 3)  
**Flow:**

1. System displays the resolved request as JSON instead of sending it.
2. System exits with code 0; member data remains unchanged.
3. Use case ends.

### A3: Nothing to Update

**Trigger:** Admin supplies only `--mail` (step 2)  
**Flow:**

1. System reports that a name, mobile phone, or data field must be supplied.
2. System exits with code 1 (NFR-004).
3. Use case ends.

### A4: Invalid Data Field Value

**Trigger:** A data field value does not match its type (step 2)  
**Flow:**

1. System reports the invalid value and its data field.
2. System exits with code 1 (NFR-004).
3. Use case ends.

### A5: Name Restricted by Account State

**Trigger:** Admin changes the first or last name of a member whose account has signed up (step 3)  
**Flow:**

1. The Konzertmeister API rejects the change (BR-002).
2. System reports the HTTP status code and API error message (NFR-005) and exits with code 1 (NFR-004).
3. Use case ends.

### A6: Association Unavailable

**Trigger:** The selected association profile does not exist, or no default is set (step 3)  
**Flow:**

1. System reports the missing profile and the available profile names.
2. System exits with code 1 (NFR-004).
3. Use case ends.

### A7: Service Error

**Trigger:** The Konzertmeister API rejects the update, also when no member has the supplied email, or cannot be reached (step 3)  
**Flow:**

1. System reports the HTTP status code and API error message (NFR-005).
2. System exits with code 1 (NFR-004).
3. Use case ends.

### A8: Missing or Malformed Arguments

**Trigger:** Admin omits `--mail` or supplies a `--prop-*` value that is not in `EXT=VALUE` form (step 1)  
**Flow:**

1. System reports the argument error and exits with code 2 (NFR-004).
2. Use case ends.

## Postconditions

### Success Postconditions

- The supplied details or data fields are updated for the member.
- The CLI confirms success without expecting response content.

### Failure Postconditions

- The CLI does not confirm an update that the Konzertmeister API has not accepted.

## Business Rules

### BR-001: Member Identity and Change Requirement

`--mail` identifies the member. At least one of `--firstname`, `--lastname`, `--mobile-phone`, or a `--prop-*` value must also be supplied. The CLI uses `/api/v4/org/m2m/updatemember` for live requests.

### BR-002: Account Name Restriction

The Konzertmeister API permits first and last name changes only while the member account has not signed up. The CLI sends the requested change and reports any rejection.

### BR-003: Data Fields and Preview

Data fields follow UC-006 BR-002. `--dry-run` writes the request JSON to stdout without sending it; the preview needs no association profile. A successful live request writes a confirmation to stderr and exits with code 0.
