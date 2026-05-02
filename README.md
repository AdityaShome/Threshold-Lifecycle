# threshold-share-lifecycle-rs

Educational prototype for threshold key lifecycle operations.

## What this is

This repository models the lifecycle operations that make threshold key systems usable in practice. It is intentionally small, correctness-focused, and designed to mirror the execution style of the Lockness ecosystem.

## What this is not

This is not production cryptography.

## Scope

- Shamir secret sharing with Lagrange interpolation
- Share refresh via zero-secret polynomials
- Lost-share repair using helper contributions
- Reshare to a new threshold or participant set
- Round-based message simulation with epoch validation

## Repository layout

- src/shamir.rs: Shamir share generation and reconstruction
- src/refresh.rs: Refresh logic and epoch transitions
- src/repair.rs: Lost-share repair flow
- src/reshare.rs: Reshare to a new policy
- src/round_sim.rs: Minimal round-based message skeleton
- tests/: correctness and invariant tests

## Status

Work in progress. The current code is a scaffold with placeholders and ignored tests.

See DESIGN.md for mapping notes to Lockness conventions.
