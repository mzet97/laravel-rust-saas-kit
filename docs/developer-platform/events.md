# Installation webhooks

Use an installation bearer token and the release API version. The base path is `/api/platform/{version}/organizations/{organization_id}/branches/{branch_id}/installations/{installation_id}`. All operations require `events.manage`. Creating a subscription also requires the registered topic's read scope. For `action.completed` this is `events.read`.

| Method and suffix | Request | Success |
| --- | --- | --- |
| POST `/webhooks` | `{"topic":"action.completed","url":"https://receiver.example/webhook"}` | 200 `{"id":1,"secret":"…"}` with `Cache-Control: no-store, private`. Store the secret on receipt. |
| GET `/webhooks` | Empty | 200 array of `{id,topic,url}` for active subscriptions in the current installation generation. |
| DELETE `/webhooks/{id}` | Empty | 200 `{"deleted":1}`. Queued callbacks recheck subscription state. |
| GET `/deliveries` | Empty | 200 array of the newest 50 `{id,subscription_id,event_id,topic,status,attempts,response_code,updated_at}`. |
| GET `/deliveries/{id}/attempts` | Empty | 200 array of `{attempt,status,response_code,created_at,updated_at}` in chronological order. Another installation’s delivery ID returns 404. |

One active endpoint per topic per installation generation. Duplicate registration returns 409. Delete and create a subscription to rotate its secret. The new subscription receives future events. A development installation can use the configured exact `http://127.0.0.1:PORT/webhook` alongside its OAuth `/callback`. Production callbacks use HTTPS.

Set `DEVELOPER_LOCAL_WEBHOOK` to the full webhook URL on the local test host with `APP_ENV=local` or `testing`. The OAuth callback is configured independently.

Callbacks POST JSON with `id`, `topic`, `organization_id`, `branch_id` and `data`. Read the body as raw bytes before parsing JSON. `X-Kit-Event-Id` equals the signed body's `id`. `X-Kit-Event` equals its `topic`. `X-Kit-Signature: t=<unix>,v1=<hex>` contains HMAC-SHA256 over the timestamp in decimal, a period, and the exact body bytes, keyed by the UTF-8 signing secret. Compare the MAC in constant time, check the timestamp against a short acceptance window, then deduplicate within this subscription by topic and event ID before acknowledging with a 2xx. A receiver can see the same event more than once after a lost acknowledgement.

For installation-specific data call `actions::developer::events::emit_for(&grant, topic, event_id, payload)`. The built-in `action.completed` requires this form. Event IDs are unique per organization, branch, audience (including generation) and topic. A replay with the same data returns zero. Reusing the ID with different data returns 409. A second installation can use the same operation ID independently.

For a topic whose payload every authorized installation in a branch may receive, host applications call `actions::developer::events::emit(organization_id, branch_id, topic, event_id, payload)` with a stable event ID on retry. The result counts newly created deliveries. Register the topic and its required scope with the host before emitting. Supply a 1–128 byte ASCII event ID using letters, digits or `._:-`. The serialized envelope is limited to 64 KiB.

### Commit, queue and recovery

Call either publisher inside the business transaction. The event identity and eligible subscriptions' encrypted delivery records commit with the business change. The initial native queue dispatch waits for the outermost commit. If enqueue fails, the durable record remains pending. With an asynchronous queue the caller returns after enqueue. The sync driver executes delivery inline after commit.

Run the standard Kit queue worker and scheduler. With `developer-platform` compiled, the native scheduler discovers a recovery callback in `jobs::app_delivery`. Each minute it checks an indexed recovery deadline and enqueues up to 64 overdue records. An initial dispatch gets a two-minute grace period. Each worker atomically claims a 30-second lease. The eight-second outbound deadline covers DNS and waiting for response headers. The worker drops the response body. Transport errors, HTTP 408, 425, 429 and 5xx can retry, with at least 10 and 60 seconds between attempts and a maximum of three claims. A lost acknowledgement can cause a duplicate HTTP request. Subscription removal, lost scopes, suspension and consent generation changes cancel obsolete work. Terminal records clear their encrypted body.

Delivery log states are `pending`, `sending`, `retrying`, `delivered`, `failed` and `cancelled`. The log reports the latest response code and cumulative claim count. Its attempt history records the result of every claim, including `interrupted` for a worker whose lease expired. Failed transport can have a null response code. An HTTP request already in flight may reach the receiver after consent changes.

### Integration

The feature registers the stateless routes, models, job and optional migrations together. The recovery task uses native schedule discovery. The worker needs the application's encryption key and network access to the receiver. The [browser runbook](e2e.md) exercises the receiver against a database queue.
