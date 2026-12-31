# Use Case: Add Member

## Overview

**Use Case ID:** UC-006  
**Use Case Name:** Add Member  
**Primary Actor:** Association Admin  
**Secondary Actors:** Konzertmeister API  
**Goal:** Add a person to the association by email and optionally set member details and data fields.  
**Trigger:** A new person joins the association  
**Status:** Implemented  
**Requirements:** [FR-015, NFR-004, NFR-005, C-003](../requirements.md)

## Preconditions

- An association profile with an API key is configured for a live request (see UC-001).
- The admin is authorized to add members to the association.

## Main Success Scenario

1. Admin runs `km member add --mail person@example.com` with optional member details (BR-004) and data fields.
2. System checks the supplied data field values.
3. System selects the association profile and requests from the Konzertmeister API that the person be added to the association.
4. System reports success to the admin and exits successfully.

## Alternative Flows

### A1: Person Has No Account

**Trigger:** The supplied email does not belong to an existing account (step 3)  
**Flow:**

1. The Konzertmeister API invites the person to create an account and adds them to the association.
2. Use case continues at step 4.

### A2: Set Data Fields

**Trigger:** Admin supplies one or more `--prop-*` values (step 3)  
**Flow:**

1. System sends each checked value with its data field's external ID in the request (BR-002).
2. Use case continues at step 4.

### A3: Preview Request

**Trigger:** Admin supplies `--dry-run` (step 3)  
**Flow:**

1. System displays the resolved request as JSON instead of sending it.
2. System exits with code 0; no member is added or invited.
3. Use case ends.

### A4: Invalid Data Field Value

**Trigger:** A data field value does not match its type (step 2)  
**Flow:**

1. System reports the invalid value and its data field.
2. System exits with code 1 (NFR-004).
3. Use case ends.

### A5: Association Unavailable

**Trigger:** The selected association profile does not exist, or no default is set (step 3)  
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

### A7: Missing or Malformed Arguments

**Trigger:** Admin omits `--mail` or supplies a `--prop-*` value that is not in `EXT=VALUE` form (step 1)  
**Flow:**

1. System reports the argument error and exits with code 2 (NFR-004).
2. Use case ends.

## Postconditions

### Success Postconditions

- The person is associated with the association, or receives an invitation if no account exists.
- The CLI confirms success without expecting response content.

### Failure Postconditions

- The CLI does not confirm an addition that the Konzertmeister API has not accepted.

## Business Rules

### BR-001: Required Email and Invitation

`--mail` is required. The Konzertmeister API sends an invitation when the address has no existing account. The CLI uses `/api/v4/org/m2m/addmember` for live requests.

### BR-002: Data Fields

String, number, date-time, and Boolean data fields are supplied through repeatable `--prop-string`, `--prop-number`, `--prop-date`, and `--prop-bool` options in `EXT=VALUE` form. `EXT` is the external ID. Numbers must be finite; Boolean values are `true` or `false`. Date-times without an offset are interpreted in the machine's local timezone, following UC-003 BR-001. Select data fields cannot be set, because the Konzertmeister API input has no field for a select value.

### BR-003: Preview and Success Output

`--dry-run` writes the request JSON to stdout without sending it; the preview needs no association profile. A successful live request writes a confirmation to stderr and exits with code 0; the Konzertmeister API returns no response body.

### BR-004: Member Details

The member details are first name, last name, and mobile phone, supplied through `--firstname`, `--lastname`, and `--mobile-phone`. Each is optional.
