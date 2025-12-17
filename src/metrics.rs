use prometheus::{Registry, GaugeVec, IntGaugeVec, Opts};
use anyhow::Result;
use crate::proxmox::{Resource, StorageStatus, BackupJob};

pub struct Metrics {
    // Node metrics
    node_cpu_usage: GaugeVec,
    node_memory_usage_bytes: IntGaugeVec,
    node_memory_total_bytes: IntGaugeVec,
    node_disk_usage_bytes: IntGaugeVec,
    node_disk_total_bytes: IntGaugeVec,
    node_uptime_seconds: IntGaugeVec,
    node_status: IntGaugeVec,
    
    // VM/Container metrics
    vm_cpu_usage: GaugeVec,
    vm_cpu_count: IntGaugeVec,
    vm_memory_usage_bytes: IntGaugeVec,
    vm_memory_total_bytes: IntGaugeVec,
    vm_disk_usage_bytes: IntGaugeVec,
    vm_disk_total_bytes: IntGaugeVec,
    vm_disk_read_bytes: IntGaugeVec,
    vm_disk_write_bytes: IntGaugeVec,
    vm_network_receive_bytes: IntGaugeVec,
    vm_network_transmit_bytes: IntGaugeVec,
    vm_uptime_seconds: IntGaugeVec,
    vm_status: IntGaugeVec,
    
    // Storage metrics
    storage_used_bytes: IntGaugeVec,
    storage_total_bytes: IntGaugeVec,
    storage_available_bytes: IntGaugeVec,
    storage_active: IntGaugeVec,
    
    // Backup metrics
    backup_enabled: IntGaugeVec,
    backup_next_run_timestamp: IntGaugeVec,
}

impl Metrics {
    pub fn new(registry: &Registry) -> Result<Self> {
        // Node metrics
        let node_cpu_usage = GaugeVec::new(
            Opts::new("proxmox_node_cpu_usage_ratio", "CPU usage ratio for Proxmox nodes"),
            &["node"]
        )?;
        registry.register(Box::new(node_cpu_usage.clone()))?;
        
        let node_memory_usage_bytes = IntGaugeVec::new(
            Opts::new("proxmox_node_memory_usage_bytes", "Memory usage in bytes for Proxmox nodes"),
            &["node"]
        )?;
        registry.register(Box::new(node_memory_usage_bytes.clone()))?;
        
        let node_memory_total_bytes = IntGaugeVec::new(
            Opts::new("proxmox_node_memory_total_bytes", "Total memory in bytes for Proxmox nodes"),
            &["node"]
        )?;
        registry.register(Box::new(node_memory_total_bytes.clone()))?;
        
        let node_disk_usage_bytes = IntGaugeVec::new(
            Opts::new("proxmox_node_disk_usage_bytes", "Disk usage in bytes for Proxmox nodes"),
            &["node"]
        )?;
        registry.register(Box::new(node_disk_usage_bytes.clone()))?;
        
        let node_disk_total_bytes = IntGaugeVec::new(
            Opts::new("proxmox_node_disk_total_bytes", "Total disk space in bytes for Proxmox nodes"),
            &["node"]
        )?;
        registry.register(Box::new(node_disk_total_bytes.clone()))?;
        
        let node_uptime_seconds = IntGaugeVec::new(
            Opts::new("proxmox_node_uptime_seconds", "Uptime in seconds for Proxmox nodes"),
            &["node"]
        )?;
        registry.register(Box::new(node_uptime_seconds.clone()))?;
        
        let node_status = IntGaugeVec::new(
            Opts::new("proxmox_node_status", "Status of Proxmox nodes (1=online, 0=offline)"),
            &["node"]
        )?;
        registry.register(Box::new(node_status.clone()))?;
        
        // VM/Container metrics
        let vm_cpu_usage = GaugeVec::new(
            Opts::new("proxmox_vm_cpu_usage_ratio", "CPU usage ratio for VMs/containers"),
            &["node", "vmid", "name", "type", "status"]
        )?;
        registry.register(Box::new(vm_cpu_usage.clone()))?;
        
        let vm_cpu_count = IntGaugeVec::new(
            Opts::new("proxmox_vm_cpu_count", "Number of CPUs for VMs/containers"),
            &["node", "vmid", "name", "type"]
        )?;
        registry.register(Box::new(vm_cpu_count.clone()))?;
        
        let vm_memory_usage_bytes = IntGaugeVec::new(
            Opts::new("proxmox_vm_memory_usage_bytes", "Memory usage in bytes for VMs/containers"),
            &["node", "vmid", "name", "type", "status"]
        )?;
        registry.register(Box::new(vm_memory_usage_bytes.clone()))?;
        
        let vm_memory_total_bytes = IntGaugeVec::new(
            Opts::new("proxmox_vm_memory_total_bytes", "Total memory in bytes for VMs/containers"),
            &["node", "vmid", "name", "type"]
        )?;
        registry.register(Box::new(vm_memory_total_bytes.clone()))?;
        
        let vm_disk_usage_bytes = IntGaugeVec::new(
            Opts::new("proxmox_vm_disk_usage_bytes", "Disk usage in bytes for VMs/containers"),
            &["node", "vmid", "name", "type"]
        )?;
        registry.register(Box::new(vm_disk_usage_bytes.clone()))?;
        
        let vm_disk_total_bytes = IntGaugeVec::new(
            Opts::new("proxmox_vm_disk_total_bytes", "Total disk space in bytes for VMs/containers"),
            &["node", "vmid", "name", "type"]
        )?;
        registry.register(Box::new(vm_disk_total_bytes.clone()))?;
        
        let vm_disk_read_bytes = IntGaugeVec::new(
            Opts::new("proxmox_vm_disk_read_bytes_total", "Total disk read bytes for VMs/containers"),
            &["node", "vmid", "name", "type"]
        )?;
        registry.register(Box::new(vm_disk_read_bytes.clone()))?;
        
        let vm_disk_write_bytes = IntGaugeVec::new(
            Opts::new("proxmox_vm_disk_write_bytes_total", "Total disk write bytes for VMs/containers"),
            &["node", "vmid", "name", "type"]
        )?;
        registry.register(Box::new(vm_disk_write_bytes.clone()))?;
        
        let vm_network_receive_bytes = IntGaugeVec::new(
            Opts::new("proxmox_vm_network_receive_bytes_total", "Total network receive bytes for VMs/containers"),
            &["node", "vmid", "name", "type"]
        )?;
        registry.register(Box::new(vm_network_receive_bytes.clone()))?;
        
        let vm_network_transmit_bytes = IntGaugeVec::new(
            Opts::new("proxmox_vm_network_transmit_bytes_total", "Total network transmit bytes for VMs/containers"),
            &["node", "vmid", "name", "type"]
        )?;
        registry.register(Box::new(vm_network_transmit_bytes.clone()))?;
        
        let vm_uptime_seconds = IntGaugeVec::new(
            Opts::new("proxmox_vm_uptime_seconds", "Uptime in seconds for VMs/containers"),
            &["node", "vmid", "name", "type"]
        )?;
        registry.register(Box::new(vm_uptime_seconds.clone()))?;
        
        let vm_status = IntGaugeVec::new(
            Opts::new("proxmox_vm_status", "Status of VMs/containers (1=running, 0=stopped)"),
            &["node", "vmid", "name", "type"]
        )?;
        registry.register(Box::new(vm_status.clone()))?;
        
        // Storage metrics
        let storage_used_bytes = IntGaugeVec::new(
            Opts::new("proxmox_storage_used_bytes", "Used storage space in bytes"),
            &["node", "storage", "type", "content"]
        )?;
        registry.register(Box::new(storage_used_bytes.clone()))?;
        
        let storage_total_bytes = IntGaugeVec::new(
            Opts::new("proxmox_storage_total_bytes", "Total storage space in bytes"),
            &["node", "storage", "type", "content"]
        )?;
        registry.register(Box::new(storage_total_bytes.clone()))?;
        
        let storage_available_bytes = IntGaugeVec::new(
            Opts::new("proxmox_storage_available_bytes", "Available storage space in bytes"),
            &["node", "storage", "type", "content"]
        )?;
        registry.register(Box::new(storage_available_bytes.clone()))?;
        
        let storage_active = IntGaugeVec::new(
            Opts::new("proxmox_storage_active", "Storage active status (1=active, 0=inactive)"),
            &["node", "storage", "type"]
        )?;
        registry.register(Box::new(storage_active.clone()))?;
        
        // Backup metrics
        let backup_enabled = IntGaugeVec::new(
            Opts::new("proxmox_backup_enabled", "Backup job enabled status"),
            &["id", "node", "schedule", "storage"]
        )?;
        registry.register(Box::new(backup_enabled.clone()))?;
        
        let backup_next_run_timestamp = IntGaugeVec::new(
            Opts::new("proxmox_backup_next_run_timestamp", "Next scheduled backup run timestamp"),
            &["id", "node", "schedule", "storage"]
        )?;
        registry.register(Box::new(backup_next_run_timestamp.clone()))?;
        
        Ok(Self {
            node_cpu_usage,
            node_memory_usage_bytes,
            node_memory_total_bytes,
            node_disk_usage_bytes,
            node_disk_total_bytes,
            node_uptime_seconds,
            node_status,
            vm_cpu_usage,
            vm_cpu_count,
            vm_memory_usage_bytes,
            vm_memory_total_bytes,
            vm_disk_usage_bytes,
            vm_disk_total_bytes,
            vm_disk_read_bytes,
            vm_disk_write_bytes,
            vm_network_receive_bytes,
            vm_network_transmit_bytes,
            vm_uptime_seconds,
            vm_status,
            storage_used_bytes,
            storage_total_bytes,
            storage_available_bytes,
            storage_active,
            backup_enabled,
            backup_next_run_timestamp,
        })
    }
    
    pub fn update_resources(&self, resources: &[Resource]) {
        for resource in resources {
            match resource.resource_type.as_str() {
                "node" => self.update_node_resource(resource),
                "qemu" | "lxc" => self.update_vm_resource(resource),
                "storage" => self.update_storage_resource(resource),
                _ => {} // Ignore other resource types
            }
        }
    }
    
    fn update_node_resource(&self, resource: &Resource) {
        let node = &resource.node;
        
        if let Some(cpu) = resource.cpu {
            self.node_cpu_usage
                .with_label_values(&[node])
                .set(cpu);
        }
        
        if let Some(mem) = resource.mem {
            self.node_memory_usage_bytes
                .with_label_values(&[node])
                .set(mem as i64);
        }
        
        if let Some(maxmem) = resource.maxmem {
            self.node_memory_total_bytes
                .with_label_values(&[node])
                .set(maxmem as i64);
        }
        
        if let Some(disk) = resource.disk {
            self.node_disk_usage_bytes
                .with_label_values(&[node])
                .set(disk as i64);
        }
        
        if let Some(maxdisk) = resource.maxdisk {
            self.node_disk_total_bytes
                .with_label_values(&[node])
                .set(maxdisk as i64);
        }
        
        if let Some(uptime) = resource.uptime {
            self.node_uptime_seconds
                .with_label_values(&[node])
                .set(uptime as i64);
        }
        
        let status_value = if resource.status == "online" { 1 } else { 0 };
        self.node_status
            .with_label_values(&[node])
            .set(status_value);
    }
    
    fn update_vm_resource(&self, resource: &Resource) {
        let node = &resource.node;
        let vmid = resource.vmid.map(|v| v.to_string()).unwrap_or_default();
        let name = resource.name.as_deref().unwrap_or("unknown");
        let vm_type = &resource.resource_type;
        let status = &resource.status;
        
        if let Some(cpu) = resource.cpu {
            self.vm_cpu_usage
                .with_label_values(&[node, &vmid, name, vm_type, status])
                .set(cpu);
        }
        
        if let Some(maxcpu) = resource.maxcpu {
            self.vm_cpu_count
                .with_label_values(&[node, &vmid, name, vm_type])
                .set(maxcpu as i64);
        }
        
        if let Some(mem) = resource.mem {
            self.vm_memory_usage_bytes
                .with_label_values(&[node, &vmid, name, vm_type, status])
                .set(mem as i64);
        }
        
        if let Some(maxmem) = resource.maxmem {
            self.vm_memory_total_bytes
                .with_label_values(&[node, &vmid, name, vm_type])
                .set(maxmem as i64);
        }
        
        if let Some(disk) = resource.disk {
            self.vm_disk_usage_bytes
                .with_label_values(&[node, &vmid, name, vm_type])
                .set(disk as i64);
        }
        
        if let Some(maxdisk) = resource.maxdisk {
            self.vm_disk_total_bytes
                .with_label_values(&[node, &vmid, name, vm_type])
                .set(maxdisk as i64);
        }
        
        if let Some(diskread) = resource.diskread {
            self.vm_disk_read_bytes
                .with_label_values(&[node, &vmid, name, vm_type])
                .set(diskread as i64);
        }
        
        if let Some(diskwrite) = resource.diskwrite {
            self.vm_disk_write_bytes
                .with_label_values(&[node, &vmid, name, vm_type])
                .set(diskwrite as i64);
        }
        
        if let Some(netin) = resource.netin {
            self.vm_network_receive_bytes
                .with_label_values(&[node, &vmid, name, vm_type])
                .set(netin as i64);
        }
        
        if let Some(netout) = resource.netout {
            self.vm_network_transmit_bytes
                .with_label_values(&[node, &vmid, name, vm_type])
                .set(netout as i64);
        }
        
        if let Some(uptime) = resource.uptime {
            self.vm_uptime_seconds
                .with_label_values(&[node, &vmid, name, vm_type])
                .set(uptime as i64);
        }
        
        let status_value = if resource.status == "running" { 1 } else { 0 };
        self.vm_status
            .with_label_values(&[node, &vmid, name, vm_type])
            .set(status_value);
    }
    
    fn update_storage_resource(&self, resource: &Resource) {
        // Storage resources from cluster endpoint have limited info
        // Better data comes from node-specific storage endpoint
    }
    
    pub fn update_storage(&self, node: &str, storages: &[StorageStatus]) {
        for storage in storages {
            let labels = [
                node,
                &storage.storage,
                &storage.storage_type,
                &storage.content,
            ];
            
            self.storage_used_bytes
                .with_label_values(&labels)
                .set(storage.used as i64);
            
            self.storage_total_bytes
                .with_label_values(&labels)
                .set(storage.total as i64);
            
            self.storage_available_bytes
                .with_label_values(&labels)
                .set(storage.avail as i64);
            
            self.storage_active
                .with_label_values(&[node, &storage.storage, &storage.storage_type])
                .set(storage.active as i64);
        }
    }
    
    pub fn update_backup_jobs(&self, jobs: &[BackupJob]) {
        for job in jobs {
            let node = job.node.as_deref().unwrap_or("all");
            let storage = job.storage.as_deref().unwrap_or("local");
            let labels = [job.id.as_str(), node, job.schedule.as_str(), storage];

            self.backup_enabled
                .with_label_values(&labels)
                .set(job.enabled as i64);

            if let Some(next_run) = job.next_run {
                self.backup_next_run_timestamp
                    .with_label_values(&labels)
                    .set(next_run);
            }
        }
    }
}