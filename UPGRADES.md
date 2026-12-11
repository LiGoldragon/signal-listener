# Upgrades

## 1.0.3 — the docs describe the current contract

The README and ARCHITECTURE (and AGENTS and skills) were rewritten to the
current contract: they described an older one. The types are unchanged.

To upgrade: repin the crate. Nothing else changes for a user or an operator.

## 1.0.2 — the train; no type changes

On listener-library 0.3.0, Signal 13 (5864ab8), datom-codec 0.40
(740e59ca) and Ethos Zero 36 (e6081fcc). The Ethos source writes vectors
as `⟦T⟧`. The ordinary operations, outputs and types are unchanged.

To upgrade: repin the crate. Nothing else changes for a user or an operator.
Listener 1.2.0 takes this version, and its Nexus and translator are
deployed together, for the wire forms they carry between them changed.
