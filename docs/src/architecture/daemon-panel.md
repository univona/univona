# Daemon & Panel Architecture

Univona adopts a **Daemon + Panel** split architecture. This design decouples the game-server management core from the web management interface, enabling flexible deployment topologies that range from a single all-in-one machine to a fleet of distributed nodes.

## Core Concepts

### Daemon (守护进程)

The **Daemon** is a lightweight, community-oriented core process responsible for directly managing game-server instances on a single host. Its responsibilities include:

- Starting, stopping, and monitoring game-server processes
- Streaming console I/O (stdin / stdout / stderr)
- Collecting host-level metrics (CPU, memory, disk, network)
- Executing file operations on the instance working directory
- Exposing a local HTTP API that the Panel consumes

Each Daemon instance manages game servers that run on the **same machine** as the Daemon itself. The Daemon is intentionally kept small and self-contained so that it can be deployed on minimal-resource VPS nodes or dedicated game-server boxes without pulling in unnecessary dependencies.

> Design inspiration: the Daemon role is conceptually similar to MCSManager's daemon component, but re-implemented in Rust for lower resource usage and better concurrency.

### Panel (管理面板)

The **Panel** is the centralized management hub. It provides:

- A web-based UI for administrators and users
- Authentication, authorization, and multi-user management
- Aggregated views across all connected Daemons
- Scheduling, task automation, and event-driven workflows
- A unified REST / gRPC API surface for external integrations

The Panel does **not** manage game-server processes directly. Instead, it communicates with one or more Daemons over the network to carry out operations.

## Deployment Topologies

### 1. Official Server (All-in-One)

The simplest deployment bundles a **Panel** and a **local Daemon** into a single binary / process group. This is the recommended setup for users who run everything on one machine:

```
┌─────────────────────────────────┐
│         Official Server         │
│  ┌───────────┐  ┌────────────┐  │
│  │   Panel   │──│ Local Daemon│  │
│  └───────────┘  └────────────┘  │
│                    │             │
│              ┌─────┴──────┐     │
│              │ Game Server │     │
│              └────────────┘     │
└─────────────────────────────────┘
```

In this mode, the Panel communicates with the co-located Daemon over a loopback HTTP connection (`127.0.0.1`). From the Panel's perspective, the local Daemon is no different from a remote one.

### 2. Distributed Deployment

For larger setups, the Panel runs on a central management node while standalone Daemons are deployed independently across multiple machines:

```
                 ┌───────────┐
                 │   Panel   │
                 └─────┬─────┘
            ┌──────────┼──────────┐
            ▼          ▼          ▼
     ┌────────────┐ ┌────────────┐ ┌────────────┐
     │  Daemon A  │ │  Daemon B  │ │  Daemon C  │
     │  (Node 1)  │ │  (Node 2)  │ │  (Node 3)  │
     └─────┬──────┘ └─────┬──────┘ └─────┬──────┘
           ▼              ▼              ▼
      Game Servers   Game Servers   Game Servers
```

Each Daemon registers with the Panel and maintains a persistent connection. The Panel orchestrates operations across all nodes through a uniform HTTP API.

### 3. Standalone Daemon

A Daemon can also run in headless mode with no Panel attached. In this scenario an operator interacts with the Daemon exclusively through its local HTTP API or CLI. This is useful for:

- CI / testing environments
- Embedding Univona's process management into a larger system
- Environments where the web UI is unnecessary

## Panel <-> Daemon Communication

All communication between the Panel and Daemons uses **HTTP API** calls:

| Aspect | Detail |
|---|---|
| Transport | HTTP/1.1 or HTTP/2 (TLS optional) |
| Authentication | Shared secret / token-based |
| Direction | Panel initiates requests to Daemon |
| Real-time events | WebSocket upgrade for console streaming and push notifications |

The Daemon exposes a versioned REST API (e.g. `/api/v1/...`). The Panel stores the address and credentials for each registered Daemon and fans out requests as needed.

## Design Principles

1. **Loose coupling** -- The Panel and Daemon can be upgraded independently as long as they share a compatible API version.
2. **Minimal Daemon** -- The Daemon carries no web UI, no database, and no user management. It is a pure process-management agent.
3. **Horizontal scaling** -- Adding capacity means deploying another Daemon; the Panel handles aggregation.
4. **Secure by default** -- All cross-network Panel-Daemon traffic should be encrypted. Local (loopback) traffic may opt out for performance.
