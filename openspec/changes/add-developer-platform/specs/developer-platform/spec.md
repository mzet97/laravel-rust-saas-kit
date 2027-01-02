## ADDED Requirements

### Requirement: Optional installation authority

The host SHALL expose app capabilities only when enabled, and SHALL require the approval of a current organization manager for a specific client, branch, release and scope set.

#### Scenario: Disabled host
- **WHEN** the host starts without the feature on a new database
- **THEN** its route registry, migrations, job registry and schedule omit the platform

#### Scenario: Dashboard navigation
- **WHEN** the Kit renders navigation for the active organization
- **THEN** only a verified active manager with API management permission on an enabled host sees the developer dashboard link
- **AND** direct requests still require current authorization

#### Scenario: Separate test and production installations
- **WHEN** an author requests consent for a development client
- **THEN** only the author's sponsored sandbox can approve the draft or released version
- **AND** production clients require a released version outside a sandbox

#### Scenario: Consent replacement
- **WHEN** an upgrade adds permissions
- **THEN** the prior token retains only its existing authority until a manager approves
- **AND** after approval old credentials and proposals cannot act for the new generation

### Requirement: Scoped API and authorized execution

The API SHALL resolve the installation's live authority, require its pinned version and exact target, enforce scope and rate limits, and delegate business operations to the host.

#### Scenario: Invalid authority
- **WHEN** a caller changes the branch, organization, installation, version or requested permission beyond its grant
- **THEN** the host denies the request without returning protected data

#### Scenario: Approved actions
- **WHEN** a service or agent submits a business action
- **THEN** the host validates its inputs, records a proposal, and executes it only after explicit current approval
- **AND** retrying the same idempotency key and input does not repeat execution

#### Scenario: Embedded surface
- **WHEN** a manager opens a registered extension on a separate HTTPS host
- **THEN** a short-lived one-use ticket requires a matching installation token for redemption

### Requirement: Review and billing

A public release SHALL require independent approval before publication. Paid production access SHALL require approval of its exact amount, currency and generation.

#### Scenario: Published paid app
- **WHEN** the tenant approves the same quote twice
- **THEN** exactly one local allocation balances to the gross integer amount without charging a payment method

#### Scenario: Suspension
- **WHEN** an independent administrator suspends an app and later reinstates it
- **THEN** old credentials and grants remain invalid

### Requirement: Observable events and lifecycle

The host SHALL sign committed events for eligible subscriptions, bound retries and preserve delivery status without exposing secrets.

#### Scenario: Transient failure
- **WHEN** the external receiver responds with 503 and then accepts a retry
- **THEN** delivery history shows both attempts under one logical event and the receiver records one completion

#### Scenario: Withdrawal
- **WHEN** a tenant uninstalls an app
- **THEN** the token no longer authorizes calls and pending deliveries cannot start a new send for that generation

### Requirement: Direct marketplace consent
The Kit SHALL permit a verified manager to install the latest published public production release into an authorized branch without a publisher redirect. It SHALL check the current organization, listing terms, scopes and installation generation inside the write transaction.

#### Scenario: Stale or altered confirmation
- **WHEN** a manager confirms a changed quote or repeats an already applied generation
- **THEN** the server rejects the write without changing any grant

#### Scenario: Install without publisher authorization
- **WHEN** a manager approves the current marketplace quote
- **THEN** the Kit records the installation without issuing a token, redirecting or collecting payment

### Requirement: Optional paid access policy
The Kit SHALL allow the host to require a local settlement check after validating paid production approval.

#### Scenario: Payment reversed
- **WHEN** the installed policy stops confirming payment for a previously approved generation
- **THEN** the next grant resolution denies paid access
