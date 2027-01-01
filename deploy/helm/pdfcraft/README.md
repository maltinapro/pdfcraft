# PDFCraft Helm chart

One chart for two setups: the **production API** (`values-production.yaml`: `/v1` only) and the **demo system** (`values-demo.yaml`). Details: [Kubernetes / Helm](../../../docs/08-kubernetes-helm-outlook.md).

## Production API (`values-production.yaml`)

The backend only: no frontend, Anubis or free tokens. The values enable an HPA, a PodDisruptionBudget, a NetworkPolicy, a ServiceMonitor, the hardened `securityContext`, and read tokens/Valkey from **existing Secrets** (`backend.serviceTokensSecret` with the key `service-tokens`, `backend.valkeySecret` with the key `VALKEY_URL`; use `valkey.enabled=true` instead for the chart's own single Valkey). The Ingress is off by default because the calling application (for example FediFinance) reaches `http://<release>-backend:3000` inside the cluster.

```bash
helm pull oci://ghcr.io/maltinapro/charts/pdfcraft --version 0.1.0 --untar
helm upgrade --install pdfcraft oci://ghcr.io/maltinapro/charts/pdfcraft \
  --version 0.1.0 -n pdfcraft --create-namespace -f pdfcraft/values-production.yaml
```

As a dependency of another chart, set `fullnameOverride` so the resource names do not clash with the parent's. CI runs `helm lint` and `helm template` for both values files (`helm-lint` in `.github/workflows/ci.yml`), and the release workflow publishes the chart as an OCI chart with the release version (see "Releasing").

## Demo system

Chart for the **demo system** on a k3s cluster: frontend (nginx), backend, and one Ingress (Traefik) with a cert-manager certificate. It also deploys **Valkey** (StatefulSet with a persistent volume, append-only file) for tokens and rate limits; `/v1` works with tokens created via `tokens create-free` / `tokens create` (`kubectl exec` into the backend pod). See [Demo System](../../../docs/07-demo-system.md).

Routing on one host (same origin, no CORS):

| Path | Service |
| --- | --- |
| `/v1/*` | backend (no Anubis, token protected) |
| `/` (landing page, `/app/`) | Anubis → frontend |

Anubis (`templates/anubis.yaml`, policy in `files/botPolicy.yaml`) needs an Ed25519 key pair: run `pdfcraft-backend anubis-keygen` (e.g. `docker run --rm ghcr.io/maltinapro/pdfcraft-backend:<tag> anubis-keygen`) and set `anubis.privateKeyHex` and `anubis.publicKeyHex` (or `anubis.existingSecret`: one Secret with the keys `ED25519_PRIVATE_KEY_HEX` and `ANUBIS_PUBLIC_KEY_HEX`). See [Free token and Anubis](../../../docs/11-free-token-and-anubis.md).

Purchased tokens stay off until you set `backend.env.PAID_TOKENS_ENABLED: "true"` and `backend.mollieSecret` (a Secret with the key `MOLLIE_API_KEY`) plus `PUBLIC_URL`, `MOLLIE_REDIRECT_URL` and `PAID_PRICES` in `backend.env`; see [Purchased Tokens (Mollie)](../../../docs/12-paid-tokens-mollie.md). Receipts of these payments (small-amount invoice, § 33 UStDV) need `RECEIPT_SELLER_NAME`, `RECEIPT_SELLER_STREET`, `RECEIPT_SELLER_CITY` and `RECEIPT_VAT_RATE` in `backend.env` as well.

Buying Deutsche Post stamps (Internetmarke) stays off until you set `backend.env.INTERNETMARKE_ENABLED: "true"` and `backend.internetmarkeSecret` (a Secret with the keys `INTERNETMARKE_CLIENT_ID` and `INTERNETMARKE_CLIENT_SECRET`); see [Internetmarke](../../../docs/14-internetmarke-integration.md). Optional: `backend.env.INTERNETMARKE_SANDBOX_SHIPPING_URL` lets free tokens (watermarked drafts) buy test stamps from the Post test API; the shared test login goes into the same Secret as the optional keys `INTERNETMARKE_SANDBOX_USERNAME` and `INTERNETMARKE_SANDBOX_PASSWORD`.

## Releasing (images and chart)

The workflow `.github/workflows/release-images.yml` builds and publishes both images and the chart. It runs in two ways.

### 1. GitHub release (recommended)

1. On GitHub: Releases → **Draft a new release** → create a tag like `v0.1.0` on `main` → *Generate release notes* → **Publish release**. (Tags must look like `vX.Y.Z` or `vX.Y.Z-rc.1`, otherwise the workflow fails.)
2. The workflow builds the tagged commit and publishes:

| Artifact | Tags / version |
| --- | --- |
| `ghcr.io/maltinapro/pdfcraft-backend` and `-frontend` | `0.1.0`, `0.1` and the short commit SHA; `latest` as well unless the release is marked *pre-release* (`0.1` is not set for `-rc` versions) |
| `oci://ghcr.io/maltinapro/charts/pdfcraft` | chart `version` and `appVersion` = `0.1.0` |

Chart and images share one version, so `--version 0.1.0` installs exactly the images of release `v0.1.0`. Release notes and the checklist for the npm packages are in [`docs/release-notes/`](../../../docs/release-notes/0.33.0.md) (one file per release). The `version` in `Chart.yaml` in the repository is only a placeholder; the workflow overwrites it.

### 2. Manual run (tests, intermediate builds)

Actions → "Release images" → Run workflow, with `tag` (for example `dev`) and `chart_version` (SemVer). It builds the selected branch; chart `appVersion` becomes the tag.

### Images

- `ghcr.io/maltinapro/pdfcraft-backend`
- `ghcr.io/maltinapro/pdfcraft-frontend` (built with an empty `VITE_API_BASE_URL`, so it calls `/v1` on its own host)

Both images are **multi-arch** (`linux/amd64` and `linux/arm64`) under a single tag. The backend is compiled natively on a GitHub-hosted ARM runner (`ubuntu-24.04-arm`) instead of QEMU, which would take hours for Rust/Typst; the frontend build stage always runs on the build machine because its output is architecture independent. The `helm-lint` CI job checks the chart on every pull request and push to `main`.

**One-time step:** new GHCR packages are private. Make both images public so the cluster can pull without credentials: GitHub → your profile → Packages → the package → Package settings → Change visibility → Public. If you keep them private, create an image pull secret and add `imagePullSecrets` to the chart (not supported yet).

## Chart in GHCR (OCI)

The workflow publishes the chart after the images were built (see above).

Result: `oci://ghcr.io/maltinapro/charts/pdfcraft`. **One-time step:** set the package `charts/pdfcraft` to *Public* (Packages → Package settings → Change visibility), like the images; otherwise `helm` needs a login.

## Install

Prerequisites: k3s with Traefik (default), cert-manager with a `ClusterIssuer`, a DNS record `pdfcraft.vorneweg.org` pointing at the cluster, and the Helm CLI.

### From GHCR (recommended)

OCI charts need no `helm repo add`. Pass the full `oci://` URL and a version. Create a values file once (`demo.yaml`):

```yaml
ingress:
  host: pdfcraft.vorneweg.org
  clusterIssuer: <your-cluster-issuer>   # kubectl get clusterissuer
anubis:
  privateKeyHex: <from anubis-keygen>
  publicKeyHex: <from anubis-keygen>
```

```bash
helm upgrade --install pdfcraft oci://ghcr.io/maltinapro/charts/pdfcraft \
  --version 0.1.0 -n pdfcraft --create-namespace -f demo.yaml
```

Inspect first (optional): `helm show values oci://ghcr.io/maltinapro/charts/pdfcraft --version 0.1.0`. If the package is private: `helm registry login ghcr.io -u <github-user>` with a personal access token that has `read:packages`.

Upgrade to a new release: run the workflow with a new `chart_version`, then repeat the command with the new `--version`.

### From a local checkout

```bash
helm upgrade --install pdfcraft deploy/helm/pdfcraft \
  -n pdfcraft --create-namespace \
  -f deploy/helm/pdfcraft/values-demo.yaml \
  --set ingress.clusterIssuer=<your-cluster-issuer>
```

### Directly from k3s (no Helm CLI; Untested)

k3s ships a Helm controller. Apply this manifest on the cluster; it installs and keeps the release:

```yaml
apiVersion: helm.cattle.io/v1
kind: HelmChart
metadata:
  name: pdfcraft
  namespace: kube-system
spec:
  chart: oci://ghcr.io/maltinapro/charts/pdfcraft
  version: 0.1.0
  targetNamespace: pdfcraft
  createNamespace: true
  valuesContent: |-
    ingress:
      host: pdfcraft.vorneweg.org
      clusterIssuer: <your-cluster-issuer>
```

Argo CD and Flux can use the same OCI URL as a Helm source.

`ingress.clusterIssuer` defaults to `letsencrypt-prod`. When the images use a moving tag such as `latest` (`pullPolicy: Always`), roll out new images with:

```bash
kubectl -n pdfcraft rollout restart deploy/pdfcraft-backend deploy/pdfcraft-frontend
```

Verify:

```bash
kubectl -n pdfcraft get pods,ingress,certificate
curl -sI https://pdfcraft.vorneweg.org/        # 200 with a valid certificate
```

Then open `https://pdfcraft.vorneweg.org/` (landing page) and `/app/` and check that the preview renders. `/health` is intentionally not exposed through the ingress.

## Values

See `values.yaml`: image registry/tag (empty tag = the chart's `appVersion`), `fullnameOverride`, replicas and resources, `frontend.enabled`, `backend.autoscaling`, `backend.podDisruptionBudget`, `backend.spreadAcrossNodes`, `networkPolicy`, `backend.env` (default `MAX_CONCURRENT_COMPILES=2`), ingress host, class, TLS secret and ClusterIssuer, `backend.serviceTokensSecret` (a Secret with the key `service-tokens` holding hashed static service tokens, see [Tokens and Rate Limiting](../../../docs/05-tokens-and-rate-limiting.md#static-service-tokens)), and `nodeSelector` (global, e.g. `kubernetes.io/arch: arm64`; `backend.nodeSelector`, `frontend.nodeSelector`, `anubis.nodeSelector` and `valkey.nodeSelector` override it per component).

## Monitoring (optional)

Both resources need the Prometheus Operator CRDs and are **off by default**:

| Value | Creates |
| --- | --- |
| `metrics.podMonitor.enabled` | `PodMonitor`s for the backend (`/metrics` on port `metrics.port`, default 9090) and Anubis (`metrics.anubisPort`) |
| `metrics.serviceMonitor.enabled` | `ServiceMonitor` plus a metrics-only ClusterIP Service `<release>-backend-metrics` (alternative to the `PodMonitor`; enable only one) |
| `metrics.prometheusRule.enabled` | `PrometheusRule` with alerts (backend down, 5xx rate, slow PDFs, saturated compile slots, Valkey errors, open withdrawals) |

| `grafana.dashboards.enabled` | one `GrafanaDashboard` (Grafana Operator, `grafana.integreatly.org/v1beta1`) per file in `dashboards/*.json`: Business, Technical, Logs |

`grafana.dashboards.mode: sidecar` creates labelled `ConfigMap`s (`grafana_dashboard: "1"`, folder via annotation `grafana_folder`) for the Grafana dashboard sidecar instead; no Grafana Operator needed (`grafana.dashboards.sidecar.*` to match your sidecar). With the operator mode, set `grafana.dashboards.instanceSelector` to the labels of your `Grafana` resource and `folder` as desired. Set `metrics.podMonitor.labels` / `metrics.prometheusRule.labels` (for example `release: kube-prometheus-stack`) if your Prometheus selects resources by label. The metrics ports are container ports only: they are in no Service and no Ingress, so they are not reachable from outside the cluster. See [Observability](../../../docs/13-observability.md).

## Not included yet

- **Valkey operator / HA**: the chart runs one Valkey pod with a PVC (`valkey.persistence.size`, `valkey.persistence.storageClass`). That is enough for the demo: a few KB of tokens, restarts keep the data. For HA, snapshots and backups use an external Valkey or a Valkey operator: set `valkey.enabled=false` and `backend.env.VALKEY_URL`. See [Production](../../../docs/06-production.md).
- **Per-IP rate limit** for `/v1/free-token` and `/v1/invoices`: recommended at the edge (Cloudflare rate-limiting rule), see [Demo System](../../../docs/07-demo-system.md#where-to-rate-limit-application-vs-edge); optionally a Traefik `Middleware` as a second layer. Currently only the compile limit and pod resource limits protect the demo.
- Pinned image tags and automatic deployment from GitHub Actions (would need a kubeconfig secret).
- A NetworkPolicy for the demo's frontend and Anubis pods (the backend and Valkey have one with `networkPolicy.enabled`).
- Image pull secrets for private registries.
