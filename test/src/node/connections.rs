use super::*;

// TODO it will be removed out later, in another PR
pub fn connect_all(nodes: &[Node]) {
    for node_a in nodes.iter() {
        for node_b in nodes.iter() {
            if node_a.p2p_address() != node_b.p2p_address() {
                node_a.connect(node_b);
            }
        }
    }
}

// TODO it will be removed out later, in another PR
pub fn disconnect_all<N: Borrow<Node>>(nodes: &[N]) {
    for node_a in nodes.iter() {
        for node_b in nodes.iter() {
            if node_a.borrow().p2p_address() != node_b.borrow().p2p_address() {
                node_a.borrow().disconnect(node_b.borrow());
            }
        }
    }
}

// TODO it will be removed out later, in another PR
pub fn waiting_for_sync<N: Borrow<Node>>(nodes: &[N]) {
    waiting_for_sync_with_timeout(nodes, 120);
}

// TODO it will be removed out later, in another PR
pub fn waiting_for_sync_with_timeout<N: Borrow<Node>>(nodes: &[N], timeout_secs: u64) {
    let mut tip_headers: HashSet<kryvon_jsonrpc_types::HeaderView> =
        HashSet::with_capacity(nodes.len());
    let synced = wait_until(timeout_secs, || {
        tip_headers = nodes
            .as_ref()
            .iter()
            .map(|node| node.borrow().rpc_client().get_tip_header())
            .collect();
        tip_headers.len() == 1
    });
    if !synced {
        panic!(
            "timeout to wait for sync, tip_headers: {:?}",
            tip_headers
                .iter()
                .map(|header| header.inner.number.value())
                .collect::<Vec<BlockNumber>>()
        );
    }
    for node in nodes {
        node.borrow().wait_for_tx_pool();
    }
}

pub fn make_bootnodes_for_all<N: BorrowMut<Node>>(nodes: &mut [N]) {
    let node_multiaddrs: HashMap<String, Multiaddr> = nodes
        .iter()
        .map(|n| {
            (
                n.borrow().node_id(),
                n.borrow().p2p_address().try_into().unwrap(),
            )
        })
        .collect();
    let other_node_addrs: Vec<Vec<Multiaddr>> = node_multiaddrs
        .keys()
        .map(|id| {
            node_multiaddrs
                .iter()
                .filter(|(other_id, _)| other_id.as_str() != id.as_str())
                .map(|(_, addr)| addr.to_owned())
                .collect::<Vec<_>>()
        })
        .collect();
    for (i, node) in nodes.iter_mut().enumerate() {
        node.borrow_mut()
            .modify_app_config(|config: &mut KRYVONAppConfig| {
                info!("Setting bootnodes to {:?}", other_node_addrs[i]);
                config.network.bootnodes = other_node_addrs[i].clone();
            })
    }
    // Restart nodes to make bootnodes work
    for node in nodes.iter_mut() {
        node.borrow_mut().stop();
        node.borrow_mut().start();
        info!("Restarted node {:?}", node.borrow_mut().node_id());
    }
}

impl Node {
    pub fn connect(&self, peer: &Self) {
        self.rpc_client()
            .add_node(peer.node_id(), peer.p2p_listen());
        let peer_id = kryvon_network::extract_peer_id(&peer.p2p_listen().parse().unwrap())
            .unwrap()
            .to_base58();
        let connected = wait_until(5, || {
            self.rpc_client()
                .get_peers()
                .iter()
                .any(|p| p.node_id == peer_id)
        });
        if !connected {
            panic!("Connect outbound peer timeout, node id: {}", peer.node_id());
        }
    }

    pub fn connect_onion(&self, peer: &Self) {
        wait_until(30, || peer.get_onion_public_addr().is_some());

        let onion_pub_address = peer
            .get_onion_public_addr()
            .expect("peer onion address is not found");

        info!(
            "got peer:{}'s onion address: {}",
            peer.node_id(),
            onion_pub_address
        );

        self.rpc_client()
            .add_node(peer.node_id(), onion_pub_address.clone());
        let peer_id = kryvon_network::extract_peer_id(&onion_pub_address.parse().unwrap())
            .unwrap()
            .to_base58();
        let connected = wait_until(180, || {
            self.rpc_client()
                .get_peers()
                .iter()
                .any(|p| p.node_id == peer_id)
        });
        if !connected {
            panic!("Connect outbound peer timeout, node id: {}", peer.node_id());
        }
    }

    pub fn connect_uncheck(&self, peer: &Self) {
        self.rpc_client()
            .add_node(peer.node_id(), peer.p2p_listen());
    }

    // workaround for banned address checking (because we are using loopback address)
    // 1. checking banned addresses is empty
    // 2. connecting outbound peer and checking banned addresses is not empty
    // 3. clear banned addresses
    pub fn connect_and_wait_ban(&self, peer: &Self) {
        let rpc_client = self.rpc_client();
        assert!(
            rpc_client.get_banned_addresses().is_empty(),
            "banned addresses should be empty"
        );
        rpc_client.add_node(peer.node_id(), peer.p2p_listen());
        let result = wait_until(10, || {
            let banned_addresses = rpc_client.get_banned_addresses();
            let result = !banned_addresses.is_empty();
            banned_addresses.into_iter().for_each(|ban_address| {
                rpc_client.set_ban(ban_address.address, "delete".to_owned(), None, None, None)
            });
            result
        });
        if !result {
            panic!(
                "Connect and wait ban outbound peer timeout, node id: {}",
                peer.node_id()
            );
        }
    }

    pub fn disconnect(&self, peer: &Self) {
        for (node, remote) in [(self, peer), (peer, self)] {
            let endpoint = remote.p2p_listen();
            for connection in node.rpc_client().get_peers() {
                if connection
                    .addresses
                    .iter()
                    .any(|addr| addr.address.split("/p2p/").next() == Some(endpoint.as_str()))
                {
                    node.rpc_client().remove_node(connection.node_id);
                }
            }
        }
        let disconnected = wait_until(5, || {
            [(self, peer), (peer, self)]
                .into_iter()
                .all(|(node, remote)| {
                    let endpoint = remote.p2p_listen();
                    node.rpc_client().get_peers().iter().all(|connection| {
                        connection.addresses.iter().all(|addr| {
                            addr.address.split("/p2p/").next() != Some(endpoint.as_str())
                        })
                    })
                })
        });
        assert!(disconnected, "Disconnect timeout, node {}", peer.node_id());
    }
}
