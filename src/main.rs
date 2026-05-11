use std::collections::HashMap;

#[derive(Debug)]
struct Cluster {
    nodes: HashMap<u32, Node>,
    next_id: u32,
}

#[derive(Debug, Clone)]
struct Node {
    memory_gb: u64,
    vcpus: u32,
    healthy: bool,
}

impl Cluster {
    fn new() -> Self {
        Self {
            nodes: HashMap::new(),
            next_id: 1,
        }
    }

    fn create_node(&mut self, node: Node) -> u32 {
        let node_id = self.next_id;
        self.nodes.insert(node_id, node);
        self.next_id += 1;
        node_id
    }

    fn total_resources(&self) -> (u64, u32) {
        let mut total_memory = 0;
        let mut total_vcpus = 0;
        for node in self.nodes.values() {
            if node.healthy {
                total_memory += node.memory_gb;
                total_vcpus += node.vcpus;
            }
        }
        (total_memory, total_vcpus)
    }
}

fn main() {
    let mut cluster = Cluster::new();

    let node_a = Node {
        memory_gb: 8,
        vcpus: 2,
        healthy: true,
    };

    let node_b = Node {
        memory_gb: 4,
        vcpus: 2,
        healthy: true,
    };

    cluster.create_node(node_a);
    cluster.create_node(node_b);

    println!("Cluster state:\n{:#?}", cluster);

    let (mem, cpu) = cluster.total_resources();
    println!("Total cluster resources: {} GB memory, {} vCPUs", mem, cpu);
}
