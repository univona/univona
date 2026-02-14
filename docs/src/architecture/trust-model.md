# Three-Layer Trust Model

Univona supports three distinct encryption modes for channels, giving community administrators explicit control over the privacy/compliance trade-off.

## Modes

### Mode A — P2P End-to-End Encryption (`e2e_required`)

- **Protocol**: X3DH key exchange + Double Ratchet (Signal protocol).
- **Server role**: Zero-knowledge relay. The daemon stores only opaque ciphertext; it cannot read, index, or search message content.
- **Security guarantee**: Forward secrecy, post-compromise security, deniability.
- **Who can read**: Only the intended recipient's device.
- **Use case**: High-privacy communities, whistleblower channels, sensitive DMs.

### Mode B — Server-Routed Plaintext (`plaintext`, default)

- **Protocol**: Messages are transmitted and stored in plaintext on the daemon.
- **Server role**: Full content visibility. Messages are archived in `plaintext_content` for compliance, audit, full-text search, and plugin access.
- **Security guarantee**: TLS in transit; at-rest protection depends on infrastructure.
- **Who can read**: Server operator, community admins with `ViewAuditLog` permission.
- **Use case**: Public communities, regulated industries, customer support.

### Mode C — Admin-Enabled Encryption (`admin_encrypted`)

- **Protocol**: Same as Mode A (X3DH + Double Ratchet).
- **Server role**: Same as Mode A (zero-knowledge relay).
- **Difference from Mode A**: The encryption is *admin-initiated* rather than protocol-enforced. The admin explicitly opts in to encryption and acknowledges they are giving up server-side audit capability.
- **Who can read**: Only participants with session keys.
- **Use case**: Admin who wants privacy for their community but doesn't require the protocol-level guarantee.

## Data Flow

```
Mode B (plaintext):
  Client → [plaintext envelope] → Daemon → stores plaintext_content, is_encrypted=false
                                         → relays to recipient

Mode A / C (encrypted):
  Client → [encrypted envelope, is_encrypted=true] → Daemon → stores ciphertext only, plaintext_content=NULL
                                                             → relays to recipient
  Recipient → decrypts locally with Double Ratchet session
```

## Threat Model

| Threat                        | Mode A | Mode B | Mode C |
|-------------------------------|--------|--------|--------|
| Server compromise reads msgs  | Safe   | Exposed| Safe   |
| MITM on TLS                   | Safe   | Exposed| Safe   |
| Admin reads messages          | Safe   | Can    | Safe   |
| Law enforcement subpoena      | No plaintext | Has plaintext | No plaintext |
| Rogue plugin reads content    | No (content=None) | Yes | No (content=None) |
| Forward secrecy               | Yes    | No     | Yes    |
| Message searchability (server)| No     | Yes    | No     |

## Security Properties

- **Forward secrecy** (Mode A/C): Compromise of long-term keys does not reveal past messages.
- **Post-compromise security** (Mode A/C): After a session key compromise, security is restored after a few message exchanges via ratchet.
- **Deniability** (Mode A/C): Ciphertexts cannot be proven to come from a specific sender to a third party.
- **Compliance readiness** (Mode B): Full plaintext archive for regulatory requirements.

## User Consent Model

- Joining a server constitutes consent to that server's data policy.
- When a user first connects to a server running in Mode B (plaintext), the client displays a one-time privacy notice: *"This server stores messages in plaintext. The server operator can read your messages."*
- The user's acknowledgment is persisted in `SharedPreferences` per server, so the dialog is shown only once.
- Mode A/C channels show a green lock badge; Mode B channels show a gray shield badge.

## Plugin Interaction

Plugins receive a `PluginEvent::MessageReceived` event. The `content` field behavior varies by mode:

| Mode | `content` field |
|------|-----------------|
| B (plaintext) | `Some(plaintext_string)` |
| A (e2e_required) | `None` — plugin cannot access encrypted content |
| C (admin_encrypted) | `None` — same as Mode A |

Plugins that require message content (e.g., moderation bots) should only be deployed on Mode B channels.

## RBAC

Changing a channel's encryption policy requires the `ManageChannelEncryption` permission, which is granted to `Admin` and `Owner` roles.

## API

### Set Encryption Policy

```
PUT /api/v1/channels/{id}/encryption-policy
Content-Type: application/json
Authorization: Bearer <token>

{
  "encryption_policy": "e2e_required"  // or "plaintext", "admin_encrypted"
}
```

### Response

The `ChannelResponse` object includes an `encryption_policy` field:

```json
{
  "id": "...",
  "name": "general",
  "encryption_policy": "plaintext",
  ...
}
```

## Database Schema

```sql
-- Added to channels table
ALTER TABLE channels ADD COLUMN encryption_policy VARCHAR(32) NOT NULL DEFAULT 'plaintext';

-- Added to messages table
ALTER TABLE messages ADD COLUMN plaintext_content TEXT;
ALTER TABLE messages ADD COLUMN is_encrypted BOOLEAN NOT NULL DEFAULT false;
```

## Migration Path

1. All existing channels default to `plaintext` (Mode B), preserving current behavior.
2. All existing messages default to `is_encrypted = false`.
3. Admins can switch channels to `e2e_required` or `admin_encrypted` at any time.
4. Switching from encrypted → plaintext does **not** retroactively decrypt old messages.
5. Switching from plaintext → encrypted does **not** retroactively encrypt old messages.

## Wire Protocol

The `Envelope` protobuf gains a `bool is_encrypted = 10` field. Clients set this based on the channel's encryption policy before sending. The daemon uses this flag plus the channel policy to determine storage behavior.

```protobuf
message Envelope {
  // ... existing fields ...
  bool is_encrypted = 10;
}

enum ChannelEncryptionPolicy {
  CHANNEL_ENCRYPTION_POLICY_UNSPECIFIED = 0;
  CHANNEL_ENCRYPTION_POLICY_PLAINTEXT = 1;
  CHANNEL_ENCRYPTION_POLICY_E2E_REQUIRED = 2;
  CHANNEL_ENCRYPTION_POLICY_ADMIN_ENCRYPTED = 3;
}
```

## Client Behavior Summary

| Channel Policy | Send | Receive |
|---------------|------|---------|
| `plaintext` | Always send plaintext, `is_encrypted=false` | Display content directly |
| `e2e_required` | Must encrypt via Double Ratchet, `is_encrypted=true` | Decrypt via Double Ratchet |
| `admin_encrypted` | Must encrypt via Double Ratchet, `is_encrypted=true` | Decrypt via Double Ratchet |
