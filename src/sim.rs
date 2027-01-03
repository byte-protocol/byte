//! Simulation of several nodes in memory (no internet, no telephony).
//! Used by the tests and by the `byte-sim` program.

use crate::balance::{AccountId, Amount, Credential, Genesis};
use crate::crypto::{KeySet, NodeId};
use crate::node::{Node, Wallet};
use crate::transport::{new_ether, EtherRef, MemoryTransport};
use crate::vault::SoftwareVault;

pub struct Mesh {
    pub ether: EtherRef,
    pub nodes: Vec<Node>,
    pub genesis: Genesis,
    /// Software root that issues the vault credentials in the simulation
    /// (on real devices: the attestation root of the chip manufacturer).
    pub root: KeySet,
}

impl Mesh {
    /// `users` nodes with their own vault. At the start, the whole supply belongs to the first (start account).
    pub fn new(users: usize, supply: Amount) -> Mesh {
        let root = KeySet::new();
        let vault_keys: Vec<KeySet> = (0..users).map(|_| KeySet::new()).collect();
        let genesis = Genesis::create("BYTE-simulation", vec![root.id()], &[(vault_keys[0].id(), supply)])
            .expect("genesis valid");
        let mut n = Mesh { ether: new_ether(), nodes: vec![], genesis, root };
        for k in vault_keys {
            n.node_with_vault(k);
        }
        let q = n.genesis.allocation[0].clone();
        n.nodes[0].accept_receipt(q).expect("start account");
        n
    }

    fn node_with_vault(&mut self, k: KeySet) -> usize {
        let credential = Credential::issue(&self.root, k.id());
        let t = SoftwareVault::new(k, credential, self.genesis.clone()).expect("vault");
        self.add_node(Wallet::Vault(Box::new(t)))
    }

    pub fn add_node(&mut self, wallet: Wallet) -> usize {
        let i = self.nodes.len();
        let t = MemoryTransport::new(&self.ether, &format!("mem:{i}"));
        let mut k = Node::new(KeySet::new(), wallet, self.genesis.clone(), Box::new(t));
        k.settings.range = 6;
        self.nodes.push(k);
        i
    }

    /// Device without a chip that collects receipts for the vault of node `owner`.
    pub fn add_collector(&mut self, owner: usize) -> usize {
        let b: AccountId = self.nodes[owner].account();
        self.add_node(Wallet::collector(b))
    }

    /// Standard mesh: nodes in a chain, offers exchanged.
    pub fn chain(users: usize, supply: Amount) -> Mesh {
        let mut n = Mesh::new(users, supply);
        for i in 0..users.saturating_sub(1) {
            n.connect(i, i + 1);
        }
        n.run();
        n.announce();
        n
    }

    pub fn announce(&mut self) {
        for k in &mut self.nodes {
            k.announce();
        }
        self.run();
    }

    pub fn id(&self, i: usize) -> NodeId {
        self.nodes[i].id()
    }

    pub fn account(&self, i: usize) -> AccountId {
        self.nodes[i].account()
    }

    pub fn ids(&self, idx: &[usize]) -> Vec<NodeId> {
        idx.iter().map(|i| self.id(*i)).collect()
    }

    pub fn connect(&mut self, i: usize, j: usize) {
        let adr = self.nodes[j].address();
        self.nodes[i].connect(&adr).expect("connect");
    }

    /// Lets all nodes work until nothing is in flight any more. Returns the steps.
    pub fn run(&mut self) -> usize {
        let mut steps = 0;
        loop {
            let mut something = false;
            for k in &mut self.nodes {
                while k.step() {
                    something = true;
                    steps += 1;
                    assert!(steps < 5_000_000, "simulation hangs");
                }
            }
            if !something {
                return steps;
            }
        }
    }

    /// Reissue open relaying invoices until nothing changes any more.
    pub fn settle(&mut self) {
        for _ in 0..20 {
            let before: Vec<Amount> = self.nodes.iter().map(|k| k.balance()).collect();
            for k in &mut self.nodes {
                k.renew_invoices();
            }
            self.run();
            if self.nodes.iter().map(|k| k.balance()).collect::<Vec<_>>() == before {
                return;
            }
        }
    }

    /// Sum of all balances (vaults, collectors, receipts to carry).
    pub fn total(&self) -> Amount {
        self.nodes
            .iter()
            .map(|k| k.balance() + k.to_carry.iter().map(|q| q.amount).sum::<Amount>())
            .sum()
    }
}
