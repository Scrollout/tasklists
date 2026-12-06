
<!-- EARS: While <precondition(s)>, When <trigger>, System SHALL <response(s)>. Put every condition before System SHALL. If a requirement has both a state and a trigger: use Complex. -->

- **FR-001** (Ubiquitous): System SHALL [response], e.g. "System SHALL list documents newest first"
- **FR-002** (Event-driven): **When** [trigger], System SHALL [response], e.g. "**When** the user uploads a document, System SHALL add it to the library"
- **FR-003** (State-driven): **While** [state that holds, not an event], System SHALL [response], e.g. "**While** the library is empty, System SHALL show an empty-library message"
- **FR-004** (Unwanted behavior): **If** [fault, failure, or error, e.g. invalid input, a failed read or write, a conflicting request], **then** System SHALL [response], e.g. "**If** the file exceeds the size limit, **then** System SHALL reject the upload and show the limit"
- **FR-005** (Optional feature): **Where** [feature is included], System SHALL [response], e.g. "**Where** the product includes virus scanning, System SHALL scan each upload"
- **FR-006** (Complex): **While** [state that holds, not an event], **when** [trigger], System SHALL [response], e.g. "**While** the library is empty, **when** the user opens the library, System SHALL show an empty-library message"

*Example of marking unclear requirements:*

- **FR-007**: System SHALL authenticate users via [NEEDS CLARIFICATION: auth method not specified - email/password, SSO, OAuth?]
- **FR-008**: System SHALL retain user data for [NEEDS CLARIFICATION: retention period not specified]

