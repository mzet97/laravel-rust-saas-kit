export type App = { id: number; name: string; status: string; visibility: string; kind: string };
export type Client = {
    id: number;
    app_id: number;
    environment: string;
    client_id: string;
    redirect_uri: string;
    generation: number;
};
export type Terms = {
    version: number;
    api_version: string;
    scopes: string;
    description: string;
    price_minor: number;
    currency: string;
};
export type Release = Terms & { id: number; app_id: number; status: string };
export type Listing = Terms & {
    release_id: number;
    app_id: number;
    name: string;
    install_url?: string;
    client_id?: string;
};
export type Installation = {
    id: number;
    app_id: number;
    app_client_id: number;
    release_id: number;
    branch_id: number;
    generation: number;
    scopes: string;
    status: string;
};
export type DashboardProps = {
    organization: { id: number; name: string };
    enrolled: boolean;
    apps: App[];
    clients: Client[];
    releases: Release[];
    installed_releases: Release[];
    installed_apps: {
        installation_id: number;
        name: string;
        environment: string;
        developer_minor: number | null;
        platform_minor: number | null;
    }[];
    deliveries: {
        installation_id: number;
        topic: string;
        status: string;
        attempts: number;
        response_code: number | null;
        updated_at: string;
    }[];
    branches: { id: number; name: string }[];
    installations: Installation[];
    sandboxes: { organization_id: number; developer_org_id: number }[];
    usage: { installation_id: number; total: number; denied: number; requests: number; updated_at: string }[];
    activity: { action: string; resource_type: string; resource_id: number | string | null; created_at: string }[];
    proposals: {
        id: number;
        action: string;
        status: string;
        installation_id: number;
        input: Record<string, unknown>;
        created_at: string;
    }[];
    scope_names: string[];
    is_admin: boolean;
    extensions: { id: number; installation_id: number; label: string; point: string }[];
    publisher_usage: { app_id: number; active_installs: number; total: number; denied: number }[];
};
