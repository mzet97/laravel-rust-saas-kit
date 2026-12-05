use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::UploadedFile as HttpUploadedFile;
use laravel::inertia::{self, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::storage;
use laravel::time::ToSpan;
use serde_json::json;

use crate::actions::{audit, billing};
use crate::models::{Organization, StoredFile, User};
use crate::support::authorization::Permission;
use crate::support::tenancy::TenantContext;

#[laravel::input]
#[validate(authenticated)]
/// New file.
pub struct NewFile {
    #[validate(required, max_length(255))]
    /// Display name.
    pub name: String,
    /// Base64-encoded content (API uploads).
    #[validate(required)]
    pub content_base64: String,
    /// Content type.
    pub content_type: Option<String>,
}

fn tenant_file(file: &StoredFile, tenant: &TenantContext) -> laravel::Result<()> {
    if file.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }

    Ok(())
}

fn validate_filename(name: &str) -> laravel::Result<()> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.contains('/') || trimmed.contains('\\') || trimmed.contains("..") {
        laravel::abort!(422, "Invalid file name.");
    }
    Ok(())
}

async fn ensure_storage_capacity(organization_id: i64, size: u64) -> laravel::Result<i64> {
    let Ok(size) = i64::try_from(size) else {
        laravel::abort!(422, "File is too large.");
    };

    let plan = billing::plan_for_organization(organization_id).await?;
    if let Some(Some(limit)) = plan.limits.get("storage.max_bytes") {
        // Compute current bytes directly in SQL instead of loading all rows into RAM (`KIT-REV-04`).
        let rows = db::query!(
            "SELECT CAST(COALESCE(SUM(size_bytes), 0) AS BIGINT) AS used FROM files WHERE organization_id = {organization_id}"
        )
        .select()
        .await?;
        let used: i64 = match rows.first() {
            Some(row) => row.try_get("used")?,
            None => 0,
        };
        if used.checked_add(size).is_none_or(|total| total > *limit) {
            laravel::abort!(422, "Storage limit reached for the current plan.");
        }
    }

    Ok(size)
}

/// Api index.
pub async fn api_index(user: Authenticated<User>, request: Request) -> laravel::Result<Json<Vec<StoredFile>>> {
    let tenant = TenantContext::for_api_request(&user, &request).await?;
    if !tenant.can_permission(Permission::FilesRead) {
        laravel::abort!(403, "Your role cannot read files.");
    }
    let files = StoredFile::query()
        .filter(StoredFile::organization_id.eq(tenant.organization.id))
        .order_by(StoredFile::id.desc())
        .get()
        .await?;

    Ok(Json(files))
}

/// Api store.
pub async fn api_store(
    user: Authenticated<User>,
    form: laravel::validation::ValidRequest<NewFile>,
) -> laravel::Result<Json<StoredFile>> {
    let (input, request) = form.into_parts();
    let tenant = TenantContext::for_api_request(&user, &request).await?;
    if !tenant.can_permission(Permission::FilesWrite) {
        laravel::abort!(403, "Your role cannot upload files.");
    }

    // Storage keys are server-generated; names with separators or
    // traversal segments are rejected, never sanitized silently.
    validate_filename(&input.name)?;

    use base64::Engine;
    let bytes = match base64::engine::general_purpose::STANDARD.decode(&input.content_base64) {
        Ok(bytes) => bytes,
        Err(_) => laravel::abort!(422, "content_base64 is not valid base64."),
    };
    let size = ensure_storage_capacity(tenant.organization.id, bytes.len() as u64).await?;

    let key = format!(
        "tenants/{}/{}/{}",
        tenant.organization.id,
        laravel::str::random(16),
        input.name
    );

    storage::put(&key, bytes).await?;

    let org_id = tenant.organization.id;
    let user_id = user.id;
    let name = input.name.clone();
    let content_type = input.content_type.clone();
    let key_for_db = key.clone();

    let file_result = db::transaction_with_attempts(3, async |_| {
        let _locked_org = Organization::query()
            .filter(Organization::id.eq(org_id))
            .lock_for_update()
            .first()
            .await?;

        ensure_storage_capacity(org_id, size as u64).await?;

        let file = create!(StoredFile {
            organization_id: org_id,
            user_id: user_id,
            name: name.clone(),
            storage_key: key_for_db.clone(),
            size_bytes: size,
            content_type: content_type.clone(),
        })
        .await?;

        audit::record(Some(user_id), Some(org_id), "file.uploaded", "file", Some(file.id)).await?;
        Ok(file)
    })
    .await;

    match file_result {
        Ok(file) => Ok(Json(file)),
        Err(err) => {
            let _ = storage::delete(&key).await;
            Err(err)
        }
    }
}

/// Api download.
pub async fn api_download(
    user: Authenticated<User>,
    file: StoredFile,
    request: Request,
) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = TenantContext::for_api_request(&user, &request).await?;
    tenant_file(&file, &tenant)?;
    if !tenant.can_permission(Permission::FilesRead) {
        laravel::abort!(403, "Your role cannot read files.");
    }

    // Private files are reached only through short-lived signed URLs.
    let url = storage::temporary_url(&file.storage_key, 5.minutes()).await?;

    Ok(Json(json!({ "url": url, "expires_in_seconds": 300 })))
}

/// Api destroy.
pub async fn api_destroy(
    user: Authenticated<User>,
    file: StoredFile,
    request: Request,
) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = TenantContext::for_api_request(&user, &request).await?;
    tenant_file(&file, &tenant)?;
    if !tenant.can_permission(Permission::FilesWrite) {
        laravel::abort!(403, "Your role cannot delete files.");
    }

    let key = file.storage_key.clone();
    let file_id = file.id;
    let file = file;
    file.delete().await?;
    storage::delete(&key).await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "file.deleted",
        "file",
        Some(file_id),
    )
    .await?;

    Ok(Json(json!({ "deleted": file_id })))
}

// ---- Web pages ----

#[laravel::input]
#[validate(authenticated)]
/// Web upload.
pub struct WebUpload {
    /// File.
    pub file: HttpUploadedFile,
}

/// Web page.
pub async fn web_page(user: Authenticated<User>, session: Session) -> laravel::Result<laravel::inertia::Page> {
    let tenant = TenantContext::from_session(&user, &session).await?;
    let files = StoredFile::query()
        .filter(StoredFile::organization_id.eq(tenant.organization.id))
        .order_by(StoredFile::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Files/Index",
        props! { files, organization => &tenant.organization },
    ))
}

/// Web store.
pub async fn web_store(
    user: Authenticated<User>,
    session: Session,
    Valid(input): Valid<WebUpload>,
) -> laravel::Result<Redirect> {
    let tenant = TenantContext::from_session_for_write(&user, &session).await?;
    if !tenant.can_permission(Permission::FilesWrite) {
        laravel::abort!(403, "Your role cannot upload files.");
    }

    let name = input.file.client_name().to_string();
    validate_filename(&name)?;

    // Multipart uploads stream to temporary files. Check the file metadata
    // against the tenant quota before reading the contents into memory.
    let size = ensure_storage_capacity(tenant.organization.id, input.file.size()).await?;
    let bytes = input.file.bytes().await?;

    let key = format!(
        "tenants/{}/{}/{}",
        tenant.organization.id,
        laravel::str::random(16),
        name
    );
    storage::put(&key, bytes).await?;

    let org_id = tenant.organization.id;
    let user_id = user.id;
    let key_for_db = key.clone();

    let res = db::transaction_with_attempts(3, async |_| {
        let _locked_org = Organization::query()
            .filter(Organization::id.eq(org_id))
            .lock_for_update()
            .first()
            .await?;

        ensure_storage_capacity(org_id, size as u64).await?;

        let file = create!(StoredFile {
            organization_id: org_id,
            user_id: user_id,
            name: name.clone(),
            storage_key: key_for_db.clone(),
            size_bytes: size,
        })
        .await?;

        audit::record(Some(user_id), Some(org_id), "file.uploaded", "file", Some(file.id)).await?;
        Ok(())
    })
    .await;

    if let Err(err) = res {
        let _ = storage::delete(&key).await;
        return Err(err);
    }

    Ok(Redirect::back().with("status", "File uploaded."))
}

/// Web download.
pub async fn web_download(user: Authenticated<User>, session: Session, file: StoredFile) -> laravel::Result<Redirect> {
    let tenant = TenantContext::from_session(&user, &session).await?;
    tenant_file(&file, &tenant)?;
    if !tenant.can_permission(Permission::FilesRead) {
        laravel::abort!(403, "Your role cannot read files.");
    }

    let url = storage::temporary_url(&file.storage_key, 5.minutes()).await?;

    Ok(Redirect::to(&url))
}

/// Web destroy.
pub async fn web_destroy(user: Authenticated<User>, session: Session, file: StoredFile) -> laravel::Result<Redirect> {
    let tenant = TenantContext::from_session_for_write(&user, &session).await?;
    tenant_file(&file, &tenant)?;
    if !tenant.can_permission(Permission::FilesWrite) {
        laravel::abort!(403, "Your role cannot delete files.");
    }

    let key = file.storage_key.clone();
    let file_id = file.id;
    let file = file;
    file.delete().await?;
    storage::delete(&key).await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "file.deleted",
        "file",
        Some(file_id),
    )
    .await?;

    Ok(Redirect::back().with("status", "File deleted."))
}
