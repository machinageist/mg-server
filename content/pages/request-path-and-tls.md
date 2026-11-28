---
title: "Request path and TLS: from the browser to the application"
date: 2026-11-28
summary: "Tracing one HTTPS request through DNS, a CDN edge, an outbound tunnel, and a reverse proxy: where TLS ends, what the handshake proves, and who signs the certificate."
tags: [education, networking, tls, cdn, nat]
---

## Overview

Loading a page over HTTPS looks like one connection. In practice it is a chain of
**hops**: separate connections, each with its own endpoints and its own protection.
Being able to name every hop, and say where traffic is encrypted and where it is
not, is the difference between "the site uses HTTPS" and understanding what that
actually protects.

This page uses this site as the worked example. A request to
`https://machinageist.dev/learn` passes through DNS, a Cloudflare edge server, a
Cloudflare Tunnel, a Caddy reverse proxy, and finally the Axum application.

## How it works

### The hops

| Hop | What it does |
|---|---|
| DNS | Returns the CDN's **edge** addresses, never the origin's own address |
| CDN edge | Terminates the visitor's TLS session and reads the request |
| Tunnel | Carries requests from the edge to the origin over an encrypted link the origin opened |
| Reverse proxy | Receives the request on the origin host and forwards it to the application |
| Application | Middleware, then the router, then a handler builds the HTML |

The response goes back up the same chain.

### The tunnel runs outbound

A traditional self-hosted site forwards inbound port 443 from the router to the
server. A tunnel reverses the direction:

- A daemon on the origin, **cloudflared**, makes **outbound** connections to
  Cloudflare and keeps them open.
- Visitors' requests are sent **down** those existing connections.
- No port forward exists, and nothing listens on the home network's public
  address.

This is NAT behaviour. A router doing **PAT** keeps a **state table** of
connections that started on the inside, and lets replies on those flows back in. A
port scan of the public address is a **new inbound** connection. It matches no
table entry and no port forward, so it is dropped. That is why ports 80 and 443
can scan closed while the site loads normally. The difference is **direction**,
not which port the tunnel uses.

### Where TLS starts and ends

**TLS** gives one connection **encryption**, **integrity**, and **authentication**.
It protects that connection only. The point where traffic is decrypted is where
TLS **terminates**.

| Hop | Protection |
|---|---|
| Browser → CDN edge | TLS, terminated at the edge |
| Edge → cloudflared | Encrypted tunnel |
| cloudflared → reverse proxy | Plain HTTP on the loopback interface |
| Reverse proxy → application | Plain HTTP on the loopback interface |

Three consequences follow:

- **The CDN can read the plaintext request.** It is one endpoint of the visitor's
  TLS session. "Encrypted in transit" always means encrypted *to the TLS
  endpoint*.
- **The response is encrypted twice on the way back**: by cloudflared into the
  tunnel, then again by the edge into the visitor's TLS session.
- **Plain HTTP on loopback is an acceptable tradeoff.** Only the host itself can
  reach `127.0.0.1`. Anyone able to read loopback traffic already has the host, so
  TLS on that hop would not stop them.

On this site the reverse proxy does no TLS at all. Caddy normally obtains
certificates automatically, but that is switched off because the edge already
terminates TLS. The same reasoning explains why the application reads the
visitor's address from the `CF-Connecting-IP` header: every connection it
actually receives comes from the loopback address.

### What the TLS 1.3 handshake proves

The handshake has two problems to solve over a wire anyone might read:

1. Agree on a **shared secret key** without ever sending it.
2. **Prove identity**: show the browser it is talking to whoever legitimately
   holds the domain.

The sequence:

1. **ClientHello**: the browser's supported ciphers, its **key share**, and the
   **SNI** field naming the host it wants. SNI is how an edge serving many domains
   on shared addresses picks the right certificate.
2. **ServerHello**: the chosen cipher and the server's key share. Both sides now
   compute the same secret, and everything after this point is encrypted.
3. **Certificate**: "this public key belongs to machinageist.dev", signed by a
   certificate authority.
4. **CertificateVerify**: a signature over *this handshake*, made with the
   **private key** that matches the certificate.
5. **Finished** from both sides. Then `GET /learn` is sent encrypted.

The key exchange (**ECDHE**, a Diffie-Hellman variant) uses fresh random values
for every connection. The certificate's key is not involved. This gives **forward
secrecy**: if the private key leaks later, recorded past sessions still cannot be
decrypted. TLS 1.2 and earlier allowed RSA key exchange, which *did* use the
certificate key. TLS 1.3 removed it.

**Encryption alone proves nothing.** An attacker can copy a certificate, because
certificates are public, and complete a key exchange with a visitor. They cannot
produce CertificateVerify without the private key, so the browser rejects the
connection. The signature is what ties the encrypted channel to the domain.

### Holding the key is not the same as signing the certificate

| Role | Who, for this site | What it allows |
|---|---|---|
| Holds the private key | Cloudflare | Producing CertificateVerify, which makes it the TLS endpoint |
| Signed the certificate | Let's Encrypt | Vouching that the key belongs to whoever controls the domain |

The certificate authority never sees the private key. It is sent only the public
key to sign, so it cannot read traffic. It vouches **once, at issuance**, after
checking that the requester controls the domain (**domain validation**). On each
visit the **browser** checks the signature itself, against root certificates
already installed in the browser or operating system. The CA is not contacted.

Certificates are usually signed by an **intermediate** CA rather than the root
directly. The root signs the intermediate, and the intermediate signs the site's
certificate. That sequence is the **certificate chain**.

### Inside the application

Three different jobs happen once the request reaches Axum:

- **Middleware** wraps *every* request. Each layer receives the request plus
  `next`, and either calls `next` to pass it inward or returns a response itself.
  This site's rate limiter returns `429 Too Many Requests` without calling `next`,
  so a throttled request never reaches a handler.
- **The router** is the routing table. It maps the path `/learn` to one handler.
- **The handler** builds the page, here by rendering Markdown through a template.

## On the device

Everything below works from any machine against any site you are allowed to
inspect. The output shown is from this site.

Response headers show which hop answered:

```text
$ curl -sI https://machinageist.dev/learn
HTTP/2 200
server: cloudflare
cf-ray: ...
```

`server: cloudflare` and the `cf-ray` request ID come from the edge, not from the
application. The edge is the TLS endpoint the browser talks to.

The certificate shows who it names and who signed it:

```text
$ openssl s_client -connect machinageist.dev:443 -servername machinageist.dev \
    </dev/null 2>/dev/null | openssl x509 -noout -subject -issuer -dates
subject=CN=machinageist.dev
issuer=C=US, O=Let's Encrypt, CN=YE1
notBefore=Oct  7 22:51:19 2026 GMT
notAfter=Jan  5 22:51:18 2027 GMT
```

- `subject` is the domain the certificate is for.
- `issuer` is the intermediate CA that signed it, not the CDN that holds the key.
- About 90 days of validity is normal for Let's Encrypt. Renewal is automated.
- `-servername` sets SNI. Without it, an edge serving many domains may present
  a different certificate.

## Troubleshooting it

Name the hop before guessing at the cause:

- **The name does not resolve**: DNS. Nothing else has happened yet.
- **Certificate warning in the browser**: the browser-to-edge TLS session. Check
  the subject, issuer, and dates with `openssl` as above.
- **A CDN-branded error page**: the edge answered but could not reach the origin.
  Suspect the tunnel or the origin host, not DNS.
- **An application error page or a 404 from the site itself**: every network hop
  worked. The problem is in the application.
- **429 Too Many Requests**: middleware stopped the request before routing.

## Exam key points

Where this page's material shows up in the exam objectives, and what each exam
expects beyond it.

### CCNA 200-301

TLS is not a named objective in v1.1 or v2.0. The tunnel's behaviour rests on
NAT, which v1.1 covers in 4.1. In v2.0, which replaces it in February 2027, that
becomes 4.3, configuring NAT/PAT on IOS XE routers.

- PAT keeps a translation table so many inside hosts share one public address.
  Return traffic is matched to entries created by outbound connections.
- Unsolicited inbound traffic has no entry, so without a static mapping (port
  forward) it is not translated to any inside host.

### Network+ N10-009

HTTPS appears with the ports and protocols in 1.4. NAT and PAT appear under
routing technologies in 2.1. Encryption of data in transit and certificates (PKI
and self-signed) appear under the security concepts in 4.1.

- HTTPS is HTTP over TLS on TCP 443.
- PKI: a CA signs certificates. Clients trust a site's certificate because it
  chains to a root they already trust. A self-signed certificate has no such
  chain, so browsers warn on it.
- TLS protects data in transit between its two endpoints only.

## Lab

Trace a site you own, or this one:

1. Resolve the hostname with `dig` or `nslookup`. Look up who owns the returned
   addresses. Are they the origin's, or a provider's?
2. Run `curl -sI` against it. Which headers identify an edge or proxy rather
   than the application?
3. Run the `openssl` command above. Before reading the output, predict the
   subject and issuer. Then explain who holds the private key.
4. Draw the hop table for the site, marking where TLS terminates. Mark any hop
   you cannot observe from outside as unknown rather than guessing.

## Related pages

- [Content delivery networks](/learn/content-delivery-networks) — what an edge
  server is and where the CDN ends and the application begins.
- [VPNs and IPsec](/learn/vpns-and-ipsec) — tunnels at the network layer, and
  where TLS-based VPNs fit.
- [Network protocols](/learn/network-protocols) — the ports and protocols that
  TLS protects.
- [The OSI model](/learn/osi-model) — a map for placing each hop and protocol.

## Sources and further reading

This page was edited from my notes on tracing a request to this site, and checked
against the primary sources:

- [RFC 8446: The Transport Layer Security (TLS) Protocol Version 1.3](https://www.rfc-editor.org/rfc/rfc8446)
  — the handshake, CertificateVerify, and forward secrecy.
- [Cloudflare Tunnel documentation](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/)
  — how cloudflared connects outbound.
- [Caddy: Automatic HTTPS](https://caddyserver.com/docs/automatic-https) — when
  Caddy obtains certificates and how it is switched off.
- [Let's Encrypt: Chains of Trust](https://letsencrypt.org/certificates/) — the
  root and intermediate certificates.
