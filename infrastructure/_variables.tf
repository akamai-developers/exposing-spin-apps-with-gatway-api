variable "worker_node_type" {
  default     = "g6-dedicated-4"
  description = "Linode Type"
}

variable "worker_node_count" {
  default     = 1
  description = "Number of worker nodes"
}

variable "region" {
  default     = "us-sea"
  description = "Linode Region (defaults to us-sea)"
}

variable "user_tags" {
  type        = map(string)
  default     = {}
  description = "A map of tags to add to resources"
}