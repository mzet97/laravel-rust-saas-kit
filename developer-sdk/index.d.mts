export type ApiVersion = 'v1' | 'v2';
export type ResourceId = number;
export interface ClientConfig {
    platformOrigin: string;
    clientId: string;
    clientSecret: string;
    redirectUri: string;
    /** Require HTTPS for the configured platform origin, callback and new webhook destinations. */
    allowHttps?: boolean;
}
export interface AuthorizationRequest {
    releaseId: ResourceId;
    branchId: ResourceId;
    scope: string;
}
export interface Grant {
    access_token: string;
    token_type: string;
    expires_in: number;
    scope: string;
    organization_id: ResourceId;
    branch_id: ResourceId;
    installation_id: ResourceId;
    api_version: ApiVersion;
}

export interface AuthorizationGrant extends Grant {
    refresh_token: string;
    token_type: 'Bearer';
    expires_in: 3600;
}

interface InstallationCoordinates {
    installation_id: ResourceId;
    organization_id: ResourceId;
    branch_id: ResourceId;
}

export interface InstallationV1 extends InstallationCoordinates {
    api_version: 'v1';
    scopes: string[];
}

export interface InstallationV2 extends InstallationCoordinates {
    api_version: 'v2';
    scopes: string[];
    app: {
        id: ResourceId;
        kind: 'service' | 'agent';
        environment: 'development' | 'production';
    };
}

export type Installation = InstallationV1 | InstallationV2;

export interface ActionDiscovery {
    actions: string[];
    approval_required: true;
}
export interface Action {
    id: ResourceId;
    action: string;
    status: 'pending' | 'denied' | 'completed';
    output: Record<string, unknown> | null;
}

export interface WebhookSubscription {
    id: ResourceId;
    topic: string;
    url: string;
}

export interface WebhookCreated {
    id: ResourceId;
    secret: string;
}

export interface Delivery {
    id: ResourceId;
    subscription_id: ResourceId;
    event_id: string;
    topic: string;
    status: string;
    attempts: number;
    response_code: number | null;
    updated_at: string;
}

export interface DeliveryAttempt {
    attempt: number;
    status: string;
    response_code: number | null;
    created_at: string;
    updated_at: string;
}

export interface ExtensionInput {
    point: string;
    label: string;
    path: string;
}

export interface Extension extends ExtensionInput {
    id: ResourceId;
    installation_id: ResourceId;
    generation: number;
    created_at?: string;
    updated_at?: string;
}

export interface Deleted {
    deleted: number;
}

export interface Launch extends InstallationCoordinates {
    point: string;
}

export interface InstallationClient {
    read(): Promise<Installation>;
    actions(): Promise<ActionDiscovery>;
    action(id: ResourceId): Promise<Action>;
    invoke(action: string, input: Record<string, unknown>, idempotencyKey: string): Promise<Action>;
    webhooks(): Promise<WebhookSubscription[]>;
    subscribe(topic: string, url: string): Promise<WebhookCreated>;
    unsubscribe(id: ResourceId): Promise<Deleted>;
    deliveries(): Promise<Delivery[]>;
    attempts(id: ResourceId): Promise<DeliveryAttempt[]>;
    extensions(): Promise<Extension[]>;
    createExtension(input: ExtensionInput): Promise<Extension>;
    deleteExtension(id: ResourceId): Promise<Deleted>;
    redeem(ticket: string): Promise<Launch>;
}
export declare class DeveloperClient {
    constructor(config: ClientConfig);
    beginAuthorization(request: AuthorizationRequest): {
        url: string;
        exchange(callbackUrl: string | URL): Promise<AuthorizationGrant>;
    };
    installation(grant: Grant): InstallationClient;
    managedInstallation(
        grant: AuthorizationGrant,
        options: { expiresAt: number; persist: (updated: AuthorizationGrant, expiresAt: number) => Promise<void> },
    ): InstallationClient;
    refresh(grant: AuthorizationGrant): Promise<AuthorizationGrant>;
    revoke(token: string): Promise<void>;
}
export declare class PlatformError extends Error {
    readonly status: number;
    constructor(status: number);
}
export declare function loopbackUrl(value: string | URL): URL;
export declare function verifyWebhook(rawBody: Uint8Array, signature: string, secret: string): boolean;
