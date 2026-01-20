# Exposing Spin Apps on SpinKube With Gateway API

This repository contains two sample [Spin](https://spinframework.dev) applications that could be deployed to Kubernetes with [SpinKube](https://spinkube.dev) installed and exposed through Gateway API.

The [infrastructure folder](./infrastructure/) contains a Terraform project for provisioning an LKE cluster.

## Prerequisites

To use the sample, you must have the following installed on your machine

- `terraform`
- `spin`
  - Rust including the `wasm32-wasip1` target
- `kubectl` and `helm`

## Cloud Infrastructure

Check out the [infrastructure](./infrastructure/) folder. It contains a Terraform project that you can use to provision the LKE cluster.

## Sample Applications

There are currently two sample applications in this repository:

- [Greeter](./apps/greeter/) is a Spin application that responds to two routes:
  - `GET /hello`: To retrieve a general greeting
  - `GET /hello/:name`: To retrieve a greeting for `:name`
- [Prime Numbers](./apps/prime-numbers/) is a Spin applications that provides prime numbers above or below a given number. It responds to two routes:
  - `GET /above/:number`: Will return the prime number higher than `:number`
  - `GET /below/:number`: Will return the prime number higher than `:number`

Both applications have been implemented in Rust and should be distributed using the `spin registry` subcommands.

## Deploying the Spin Applications

Once you've distributed the Spin applications as OCI artifacts, you can deploy the Spin applications mentioned in [sample applications](#sample-applications) using `spin kube scaffold` and `kubectl apply` commands:

```bash
greeter_oci_artifact=<YOUR_OCI_ARTIFACT_INCLUDING_TAG_HERE>
prime_numbers_oci_artifact=<YOUR_OCI_ARTIFACT_INCLUDING_TAG_HERE>

spin kube scaffold --from $greeter_oci_artifact | kubectl apply -f -
spin kube scaffold --from $prime_numbers_oci_artifact | kubectl apply -f -
```

## Installing Gateway API CRDs & Controller

Install the Gateway API CRDs and a compliant controller on the LKE cluster. You can find detailed installation instructions at [https://gateway-api.sigs.k8s.io/guides/getting-started/#installing-a-gateway-controller](https://gateway-api.sigs.k8s.io/guides/getting-started/#installing-a-gateway-controller).

As part of the companion blog post, we used [NGINX Gateway Fabric](https://docs.nginx.com/nginx-gateway-fabric/). To install Gateway API CRDs and NGINX Gateway Fabric use the following commands:

```bash
# Install Gateway API CRDs
kubectl kustomize "https://github.com/nginx/nginx-gateway-fabric/config/crd/gateway-api/standard?ref=v2.3.0" | kubectl apply -f -

# Install NGINX Gateway Fabric using helm
helm install ngf oci://ghcr.io/nginx/charts/nginx-gateway-fabric --create-namespace -n nginx-gateway
```

You have to update the `spec.gatewayClassName` property in [`./kubernetes/gateway.yaml`](./kubernetes/gateway.yaml), if you want to use a Gateway API controller other than NGINX Gateway Fabric.

## Deploying Kubernetes Manifests

The [kubernetes](./kubernetes/) folder contains necessary manifests that you must deploy to your LKE cluster to expose both Spin applications using path-based routing. Use `kubectl` for deploying the `Gateway` and both `HTTPRoute` resources:

```bash
# Deploying the Gateway Resource
kubectl apply -f ./kubernetes/gateway.yaml

# Deploying app specific HTTPRoute Resources
kubectl apply -f ./kubernetes/httproute-greeter.yaml
kubectl apply -f ./kubernetes/httproute-primenumbers.yaml
```

## Accessing both Spin applications from outside the LKE Cluster

To access both Spin applications, you must first find the external IP address of your Gateway. Find the service created for your Gateway within the `default` namespace and note down the external IP:

```bash
kubectl get svc
```

Use `curl` to send HTTP requests to the [Greeter](./apps/greeter/) and [Prime Numbers](./apps/prime-numbers/) apps:

```bash
# Sent request to the Greeter Application
curl -i http://<GATEWAY_EXTERNAL_IP>:8080/greeter/hello/Akamai%20Developers

# Sent request to the Prime Numbers Application
curl -i http://<GATEWAY_EXTERNAL_IP>:8080/prime-numbers/above/42
```
