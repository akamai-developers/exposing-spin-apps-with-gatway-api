output "id" {
  value = linode_lke_cluster.k8s.id
}

output "kube_config" {
  value     = linode_lke_cluster.k8s.kubeconfig
  sensitive = true
}

output "api_endpoints" {
  value = linode_lke_cluster.k8s.api_endpoints
}

output "status" {
  value = linode_lke_cluster.k8s.status
}

