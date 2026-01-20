# Cloud Infrastructure

This folder contains a [Terraform](https://terraform.io) project that you could use for deploying the necessary LKE cluster

## Configuring the `linode` provider

You must provide an access token for Linode. Create a new access token with `read/write` permissions for:

- `Kubernetes`

Set the access token as environment variable:

```bash
export LINODE_TOKEN=<YOUR_TOKEN>
```

## Provision the Infrastructure

Run the following commands to initialize and provision the cloud infrastructure:

```bash
terraform init

terraform apply
```
