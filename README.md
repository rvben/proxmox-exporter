# Proxmox Exporter

A Prometheus exporter for Proxmox Virtual Environment (PVE) written in Rust. This exporter provides detailed metrics about your Proxmox cluster including nodes, VMs, containers, storage, and backup jobs.

## Features

- **Node Metrics**: CPU, memory, disk usage, uptime, and status
- **VM/Container Metrics**: Resource usage, network I/O, disk I/O, status
- **Storage Metrics**: Usage, availability, and status for each storage
- **Backup Metrics**: Job status and last run timestamps
- **Auto-reconnection**: Automatically re-authenticates if the session expires
- **SSL Support**: Can work with self-signed certificates

## Metrics Exposed

### Node Metrics
- `proxmox_node_cpu_usage_ratio` - CPU usage ratio for nodes
- `proxmox_node_memory_usage_bytes` - Memory usage in bytes
- `proxmox_node_memory_total_bytes` - Total memory in bytes
- `proxmox_node_disk_usage_bytes` - Disk usage in bytes
- `proxmox_node_disk_total_bytes` - Total disk space in bytes
- `proxmox_node_uptime_seconds` - Node uptime in seconds
- `proxmox_node_status` - Node status (1=online, 0=offline)

### VM/Container Metrics
- `proxmox_vm_cpu_usage_ratio` - CPU usage ratio
- `proxmox_vm_cpu_count` - Number of CPUs
- `proxmox_vm_memory_usage_bytes` - Memory usage in bytes
- `proxmox_vm_memory_total_bytes` - Total memory in bytes
- `proxmox_vm_disk_usage_bytes` - Disk usage in bytes
- `proxmox_vm_disk_total_bytes` - Total disk space in bytes
- `proxmox_vm_disk_read_bytes_total` - Total disk read bytes
- `proxmox_vm_disk_write_bytes_total` - Total disk write bytes
- `proxmox_vm_network_receive_bytes_total` - Total network receive bytes
- `proxmox_vm_network_transmit_bytes_total` - Total network transmit bytes
- `proxmox_vm_uptime_seconds` - VM/Container uptime in seconds
- `proxmox_vm_status` - VM/Container status (1=running, 0=stopped)

### Storage Metrics
- `proxmox_storage_used_bytes` - Used storage space in bytes
- `proxmox_storage_total_bytes` - Total storage space in bytes
- `proxmox_storage_available_bytes` - Available storage space in bytes
- `proxmox_storage_active` - Storage active status

### Backup Metrics
- `proxmox_backup_enabled` - Backup job enabled status
- `proxmox_backup_last_run_timestamp` - Last backup run timestamp

## Configuration

The exporter can be configured via environment variables:

- `PROXMOX_URL` - Proxmox server URL, required (e.g., https://proxmox.example.com:8006)
- `PROXMOX_USERNAME` - Username for authentication (e.g., root@pam)
- `PROXMOX_PASSWORD` - Password for authentication
- `METRICS_PORT` - Port to expose metrics on (default: 9221)
- `POLL_INTERVAL` - Polling interval in seconds (default: 30)
- `LOG_LEVEL` - Log level (default: info)
- `VERIFY_SSL` - Verify SSL certificates (default: true)

## Usage

### Running locally
```bash
export PROXMOX_USERNAME="root@pam"
export PROXMOX_PASSWORD="your-password"
cargo run
```

### Docker
```bash
docker run -d \
  -p 9221:9221 \
  -e PROXMOX_USERNAME="root@pam" \
  -e PROXMOX_PASSWORD="your-password" \
  -e PROXMOX_URL="https://your-proxmox:8006" \
  -e VERIFY_SSL="false" \
  --name proxmox-exporter \
  rvben/proxmox-exporter:latest
```

### Prometheus Configuration
```yaml
scrape_configs:
  - job_name: 'proxmox'
    static_configs:
      - targets: ['proxmox-exporter:9221']
    scrape_interval: 30s
```

## Building

```bash
cargo build --release
```

### Docker Build
```bash
docker build -t proxmox-exporter .
```

## Security Notes

- The exporter needs read-only access to Proxmox API
- Consider creating a dedicated user with minimal permissions
- Store credentials securely (use secrets management in production)
- Use HTTPS and verify SSL certificates when possible