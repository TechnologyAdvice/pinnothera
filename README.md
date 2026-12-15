# **pinnothera**

<!--suppress HtmlDeprecatedAttribute -->
<p align="center"><img src="img/pinnothera.svg" width="250" height="250" alt="pinnothera"></p>

Named for the pea crab (Pinnothera Faba), the smallest crab in the world,
pinnothera is a tiny utility for ensuring a Kubernetes application's SNS/SQS
topic and queue subscriptions are configured as expected whenever the application
is deployed to a cluster.

## Use

`pinnothera` is intended to run _inside_ a Kubernetes cluster, but _will_ run locally
without fuss (provided your local environment has the expected environment variables set).

### Configuration

The configuration maps each queue name to the topics it subscribes to, plus an optional
`visibilityTimeout` in seconds (0 to 43200). Set the timeout longer than the longest job a
consumer runs, or SQS hands a message that's still being worked to a second consumer.
pinnothera sets it on every run, and leaves the queue's current value alone when the key
is absent, so removing the key doesn't put the queue back to the SQS default of 30
seconds.

An optional `receiveMessageWaitTimeSeconds` (0 to 20) sets how long a receive waits for a
message when the consumer doesn't pass its own wait. Above 0, every such receive is a long
poll, which checks all of SQS's servers instead of a sample, so it rarely comes back empty
while messages are waiting. A consumer that sleeps after an empty receive needs this, or it
sleeps with work in the queue. It's set and left alone the same way as `visibilityTimeout`.
A value over either limit fails the run before either attribute is set. The special
`unsubscribed` entry only creates its topics.
[pinnothera-config.yaml](k8s/pinnothera-config.yaml) shows the full shape in YAML and JSON.

### In A Kubernetes Cluster

#### Prerequisites

`pinnothera` reads the intended SNS/SQS configuration for a given Kubernetes `Namespace`
from a `ConfigMap` named `sns-sqs-config` (located in the same namespace). To do so, the
`ConfigMap` must exist (obviously), but the `Namespace`'s `ServiceAccount` must also have
the appropriate permissions.

Ensure the required `ClusterRole` and `RoleBinding` exist in your local cluster:

```bash
kubectl apply -f k8s/cluster-role.yaml
kubectl apply -f k8s/role-binding.yaml -n NAMESPACE --overrides='{"subjects": [{"namespace": "NAMESPACE"}]}' 
```

#### As A Kubernetes `Job`

```bash
kubectl apply -f k8s/pinnothera-job.yaml -n NAMESPACE
```

> NOTE: If your cluster isn't running in EKS, ensure that you've edited
> [pinnothera-job.yaml](k8s/pinnothera-job.yaml) so that the correct
> AWS region and credentials are set in the container's environment.

#### As A "Bare" Kubernetes Pod

```bash
kubectl run -it configure-sns-sqs \
        --rm \
        --restart=Never \
        --env='AWS_DEFAULT_REGION=YOUR AWS REGION' \
        --env='AWS_ACCESS_KEY_ID=YOUR ACCESS KEY ID' \
        --env='AWS_SECRET_ACCESS_KEY=YOUR SECRET ACCESS KEY' \
        --image=docker.io/thewondersmith/pinnothera:latest 
```

### From Your Local Terminal

Either build your own binary using the instructions below, or download the appropriate
one for your local system from [the releases](https://github.com/the-wondersmith/pinnothera/releases), then -

```bash
export AWS_ENDPOINT='YOUR AWS ENDPOINT' \
AWS_ACCESS_KEY_ID='YOUR ACCESS KEY' \
AWS_DEFAULT_REGION='YOUR AWS REGION' \
AWS_SECRET_ACCESS_KEY='YOUR SECRET ACCESS KEY';

pinnothera
```

## Building

### For your local system

```bash
git clone https://github.com/the-wondersmith/pinnothera
cd pinnothera
cargo build --release
target/release/pinnothera
```

### For OCI / Docker Image(s)

#### Pre-compiling Binaries Locally (Linux hosts)

```bash
git clone https://github.com/the-wondersmith/pinnothera
cd pinnothera
OCI_TARGETS=(x86_64-unknown-linux-musl aarch64-unknown-linux-musl)
rustup target add "${OCI_TARGETS[@]}"
for TARGET in "${OCI_TARGETS[@]}"; do cargo build --release --target "${TARGET}"; done
```

Then move the compiled binaries into `artifacts/` with the names the Dockerfile expects:

```bash
mkdir -p artifacts
for ARCH in amd64 arm64; do
    TARGET="$( [ "$ARCH" = "amd64" ] && echo x86_64 || echo aarch64 )-unknown-linux-musl"
    cp target/${TARGET}/release/pinnothera artifacts/pinnothera-${ARCH}-linux-release
done
```

#### Pre-compiling Binaries on macOS (Apple Silicon / M-series)

`rustup target add` only installs the Rust standard library for a target; cross-compiling to Linux from macOS also requires a **linker** and (for some crates) a C toolchain for the target. The following options avoid building a full toolchain yourself (e.g. crosstool-ng).

**Use `cross`**

[`cross`](https://github.com/cross-rs/cross) runs the build inside a Docker container that already has the correct linker and toolchain. You only need Docker and Rust on the host; no need to install Linux linkers or crosstool-ng.

This repo includes a [Cross.toml](Cross.toml) that pins the Docker images for the Linux targets so `cross` uses the container instead of falling back to the host (which can happen on Apple Silicon and then fail with "couldn't install toolchain").

```bash
# Install cross
cargo install cross

# Build and copy binaries for both container platforms (uses Docker; no rustup target needed on host)
mkdir -p artifacts
for ARCH in amd64 arm64; do
    TARGET="$( [ "$ARCH" = "amd64" ] && echo x86_64 || echo aarch64 )-unknown-linux-musl"
    cross build --release --target "$TARGET"
    cp "target/${TARGET}/release/pinnothera" "artifacts/pinnothera-${ARCH}-linux-release"
done
```

---

After you have the binaries in `artifacts/` (by any of the methods above), run:

```bash
docker buildx build --push --platform='linux/arm64,linux/amd64' --tag='docker.io/{USERNAME}/pinnothera:{TAG}' --target='precompiled-pinn-image' -f Dockerfile .
```

#### Compiling Binaries w/ Docker

> WARNING: Compiling binaries using docker's `buildx` plugin generally relies on
> QEMU and has a tendency to result in weirdly flaky binaries. I haven't
> personally had very good luck doing things this way, but your mileage
> may vary.

Just run:

```bash
docker buildx build --push --platform='linux/arm64,linux/amd64' --tag='docker.io/{USERNAME}/pinnothera:{TAG}' --target='pinn-image' -f Dockerfile .
```

I *heavily* advise you to check the resulting binaries on native amd64 and arm64 hosts.
