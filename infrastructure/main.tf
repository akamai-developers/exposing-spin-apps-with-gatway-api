locals {
  default_tags = ["demo", "spinkube"]
  all_tags     = distinct(concat(local.default_tags, values(var.user_tags)))
}

resource "linode_lke_cluster" "k8s" {
  region      = var.region
  label       = "lke-exposing-spin-apps"
  k8s_version = "1.34"
  tags        = local.all_tags

  pool {
    count       = var.worker_node_count
    k8s_version = "1.34"
    type        = var.worker_node_type
    tags        = local.all_tags
  }
}