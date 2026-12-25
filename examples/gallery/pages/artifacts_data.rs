//! Made-up Artifacts data for the Artifacts block demos: two namespaces,
//! repositories with branches, tags, nested folders, Markdown and code, a
//! long history by people and agents, tokens, an empty repository and one
//! that fails to open. Everything stays in the process.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use kumo_rune::artifacts::{
    ArtifactsData, ArtifactsError, ArtifactsOptions, Author, AuthorDirectory, ChangeStatus, ChangedFile, Commit,
    CommitDetail, CommitDiff, CompareDiff, CompareMode, CreateMode, CreateRepoInput, DiffFile, DiffFileContents,
    DiffFileKind, ErrorCode, FileContents, FileData, ListResource, Location, NewToken, Page, Person, RefEntry, Refs,
    Repo, Resource, Tab, Timestamp, Token, TokenScope, TokenState, TreeEntry, TreeEntryType, iso_from_millis,
};

// =============================================================================
// People and agents
// =============================================================================

const MAYA: (&str, &str) = ("Maya Chen", "maya@example.com");
const DEVON: (&str, &str) = ("Devon Park", "devon@example.com");
const PRIYA: (&str, &str) = ("Priya Raman", "priya@example.com");
const AGENT: (&str, &str) = ("workers-ai-agent", "agent@example.com");
const CI: (&str, &str) = ("artifacts-ci", "artifacts-ci@example.com");
/// `[bot]` in the name: the block marks it as an agent with no props.
const DEPS: (&str, &str) = ("deps[bot]", "deps-bot@example.com");

fn person((name, email): (&str, &str)) -> Person {
    Person { name: name.to_owned(), email: email.to_owned() }
}

fn people() -> [Person; 6] {
    [person(MAYA), person(DEVON), person(PRIYA), person(AGENT), person(CI), person(DEPS)]
}

fn agent_logo() -> String {
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 48"><rect width="48" height="48" fill="#f97716"/><path d="m9 16 7 17 8-17 8 17 7-17" stroke="white" stroke-linejoin="round" stroke-linecap="round" stroke-width="5" fill="none"/></svg>"##;
    format!("data:image/svg+xml;utf8,{}", encode_uri_component(svg))
}

fn fake_photo(from: &str, to: &str) -> String {
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><defs><linearGradient id="g" x2="1" y2="1"><stop offset="0" stop-color="{from}"/><stop offset="1" stop-color="{to}"/></linearGradient></defs><rect width="64" height="64" fill="url(#g)"/><circle cx="32" cy="25" r="12" fill="#fff" fill-opacity=".85"/><path d="M10 64c2-14 11-21 22-21s20 7 22 21z" fill="#fff" fill-opacity=".85"/></svg>"##
    );
    format!("data:image/svg+xml;utf8,{}", encode_uri_component(&svg))
}

/// Percent-encodes a value as `encodeURIComponent` does.
fn encode_uri_component(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        let keep = byte.is_ascii_alphanumeric()
            || matches!(byte, b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')');
        if keep {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn agents() -> BTreeMap<&'static str, Author> {
    BTreeMap::from([
        (
            "agent@example.com",
            Author { name: Some("Workers AI".into()), avatar_url: Some(agent_logo()), agent: Some(true), href: None },
        ),
        (
            "artifacts-ci@example.com",
            Author { name: Some("Artifacts CI".into()), agent: Some(true), ..Author::default() },
        ),
        (
            "deps-bot@example.com",
            Author { name: Some("Dependency sync".into()), agent: Some(true), ..Author::default() },
        ),
    ])
}

fn directory() -> BTreeMap<&'static str, Author> {
    BTreeMap::from([
        ("maya@example.com", Author { avatar_url: Some(fake_photo("#f97316", "#db2777")), ..Author::default() }),
        ("devon@example.com", Author { avatar_url: Some(fake_photo("#0ea5e9", "#6366f1")), ..Author::default() }),
        ("priya@example.com", Author::default()),
    ])
}

/// Mark known agents locally and leave people for the optional lookup.
pub fn demo_get_author(person: &Person) -> Option<Author> {
    agents().get(person.email.as_str()).cloned()
}

/// Static map recipe: agents and people from one record you already have.
pub fn demo_get_author_with_photos(person: &Person) -> Option<Author> {
    demo_get_author(person).or_else(|| directory().get(person.email.as_str()).cloned())
}

/// Async recipe: the answer `loadAuthors` gives for a batch of people.
pub fn demo_load_authors(people: &[Person]) -> BTreeMap<String, Option<Author>> {
    let directory = directory();
    people.iter().map(|person| (person.email.clone(), directory.get(person.email.as_str()).cloned())).collect()
}

/// Which author recipe the viewport review uses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AvatarMode {
    #[default]
    Default,
    Static,
    Async,
}

/// The author answers for a demo, as the docs page wires them.
pub fn author_directory(mode: AvatarMode) -> AuthorDirectory {
    let mut authors = AuthorDirectory::default();
    match mode {
        AvatarMode::Default => {}
        AvatarMode::Static => {
            for person in people() {
                authors.set_direct(&person, demo_get_author_with_photos(&person));
            }
        }
        AvatarMode::Async => {
            for person in people() {
                authors.set_direct(&person, demo_get_author(&person));
            }
            let loaded = demo_load_authors(&people());
            for person in people() {
                authors.loaded.insert(person.email.to_lowercase(), loaded.get(&person.email).cloned().flatten());
            }
        }
    }
    authors
}

// =============================================================================
// Files
// =============================================================================

const README: &str = r#"# agent-checkout-app

A checkout flow for a Workers storefront, built and kept up to date by an
agent. Every run pushes its work to this repository.

## Layout

| Folder | What is in it |
| --- | --- |
| [src/routes](src/routes/) | HTTP routes, one file each |
| [src/lib](src/lib/) | Payments and pricing helpers |
| [docs](docs/) | How it works, for people and agents |

Start with [the architecture notes](docs/architecture.md), then read
[`src/index.ts`](src/index.ts).

## Run it

```sh
npm install
npx wrangler dev
```

> The agent opens a branch per run (`agent/run-*`) and a person merges it.

- [x] Cart and checkout routes
- [x] Stripe webhooks
- [ ] Refunds

Raw HTML stays text: <script>alert("hi")</script>
"#;

const ARCHITECTURE: &str = r#"# Architecture

Requests reach [the router](../src/index.ts), which hands each path to a
route in [routes](../src/routes/).

## Payments

Payments go through **Stripe**. The webhook route checks the signature
before it trusts the event, and *never* logs the card.

1. The cart route prices the cart.
2. The checkout route creates a payment intent.
3. The webhook route marks the order paid.

---

Questions go to the #checkout room.
"#;

const INDEX_TS: &str = r#"import { Hono } from "hono";
import { cart } from "./routes/cart";
import { checkout } from "./routes/checkout";
import { webhooks } from "./routes/webhooks";

export interface Env {
  STRIPE_KEY: string;
  ORDERS: KVNamespace;
}

const app = new Hono<{ Bindings: Env }>();

app.route("/cart", cart);
app.route("/checkout", checkout);
app.route("/webhooks", webhooks);

app.get("/", (c) => c.text("checkout is up"));

export default app;
"#;

const CART_TS: &str = r#"import { Hono } from "hono";
import { priceCart, type CartItem } from "../lib/pricing";

export const cart = new Hono();

cart.post("/price", async (c) => {
  const items = await c.req.json<CartItem[]>();
  return c.json(priceCart(items));
});
"#;

const CHECKOUT_TS: &str = r#"import { Hono } from "hono";
import { createPaymentIntent } from "../lib/stripe";

export const checkout = new Hono<{ Bindings: { STRIPE_KEY: string } }>();

checkout.post("/", async (c) => {
  const { amount, currency } = await c.req.json();
  const intent = await createPaymentIntent(c.env.STRIPE_KEY, amount, currency);
  return c.json({ clientSecret: intent.client_secret });
});
"#;

const WEBHOOKS_TS: &str = r#"import { Hono } from "hono";
import { verifySignature } from "../lib/stripe";

export const webhooks = new Hono<{ Bindings: { STRIPE_KEY: string } }>();

webhooks.post("/stripe", async (c) => {
  const body = await c.req.text();
  const ok = await verifySignature(body, c.req.header("stripe-signature"));
  if (!ok) return c.text("bad signature", 400);
  return c.text("ok");
});
"#;

const PRICING_TS: &str = r#"export interface CartItem {
  sku: string;
  quantity: number;
  unitPrice: number;
}

/** Totals in cents. Tax is a flat 8% until the tax service lands. */
export function priceCart(items: CartItem[]) {
  const subtotal = items.reduce((sum, item) => sum + item.quantity * item.unitPrice, 0);
  const tax = Math.round(subtotal * 0.08);
  return { subtotal, tax, total: subtotal + tax };
}
"#;

/// The feature branch's pricing: tax by region, as in the sample patch.
const PRICING_REGION_TS: &str = r#"export interface CartItem {
  sku: string;
  quantity: number;
  unitPrice: number;
}

const TAX_RATES: Record<string, number> = { US: 0.08, EU: 0.2, JP: 0.1 };

/** Totals in cents, taxed at the region's rate. */
export function priceCart(items: CartItem[], region = "US") {
  const subtotal = items.reduce((sum, item) => sum + item.quantity * item.unitPrice, 0);
  const rate = TAX_RATES[region];
  if (rate === undefined) throw new Error(`No tax rate for ${region}`);
  const tax = Math.round(subtotal * rate);
  return { subtotal, tax, total: subtotal + tax };
}
"#;

/// A `git format-patch` file, for the built-in diff preview.
const TAX_PATCH: &str = r#"From 3f2a9c1d0b7e4a5f6c8d9e0f1a2b3c4d5e6f7a8b Mon Sep 17 00:00:00 2001
From: workers-ai-agent <agent@example.com>
Subject: [PATCH] Tax carts by region

---
 src/lib/pricing.ts | 11 ++++++++---
 1 file changed, 8 insertions(+), 3 deletions(-)

diff --git a/src/lib/pricing.ts b/src/lib/pricing.ts
index 1a2b3c4..5d6e7f8 100644
--- a/src/lib/pricing.ts
+++ b/src/lib/pricing.ts
@@ -4,9 +4,13 @@ export interface CartItem {
   unitPrice: number;
 }
 
-/** Totals in cents. Tax is a flat 8% until the tax service lands. */
-export function priceCart(items: CartItem[]) {
+const TAX_RATES: Record<string, number> = { US: 0.08, EU: 0.2, JP: 0.1 };
+
+/** Totals in cents, taxed at the region's rate. */
+export function priceCart(items: CartItem[], region = "US") {
   const subtotal = items.reduce((sum, item) => sum + item.quantity * item.unitPrice, 0);
-  const tax = Math.round(subtotal * 0.08);
+  const rate = TAX_RATES[region];
+  if (rate === undefined) throw new Error(`No tax rate for ${region}`);
+  const tax = Math.round(subtotal * rate);
   return { subtotal, tax, total: subtotal + tax };
 }
"#;

const STRIPE_TS: &str = r#"export async function createPaymentIntent(key: string, amount: number, currency: string) {
  const response = await fetch("https://api.stripe.com/v1/payment_intents", {
    method: "POST",
    headers: { Authorization: `Bearer ${key}` },
    body: new URLSearchParams({ amount: String(amount), currency }),
  });
  return response.json() as Promise<{ client_secret: string }>;
}

export async function verifySignature(body: string, signature: string | undefined) {
  return Boolean(signature && body);
}
"#;

const TEST_TS: &str = r#"import { describe, expect, it } from "vitest";
import { priceCart } from "../src/lib/pricing";

describe("priceCart", () => {
  it("adds tax", () => {
    expect(priceCart([{ sku: "a", quantity: 2, unitPrice: 500 }])).toEqual({
      subtotal: 1000,
      tax: 80,
      total: 1080,
    });
  });
});
"#;

const WRANGLER: &str = r#"{
  "name": "agent-checkout-app",
  "main": "src/index.ts",
  "compatibility_date": "2026-01-01",
  "kv_namespaces": [{ "binding": "ORDERS", "id": "orders" }]
}
"#;

const PACKAGE_JSON: &str = r#"{
  "name": "agent-checkout-app",
  "private": true,
  "scripts": { "dev": "wrangler dev", "test": "vitest" },
  "dependencies": { "hono": "^4.6.0" },
  "devDependencies": { "vitest": "^3.0.0", "wrangler": "^4.0.0" }
}
"#;

const WORKFLOW: &str = r#"name: test
on: [push]
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: npm ci && npm test
"#;

const ORDERS_CSV: &str = r#"order,customer,items,total_cents,status
1001,Maya Chen,2,1080,paid
1002,"Ortiz, Sam",1,540,refunded
1003,Lee Park,5,2700,paid
1004,"The ""Big"" Shop",12,6480,pending
"#;

const REGIONS_TSV: &str = "region\tcurrency\ttax_rate\nUS\tUSD\t0.08\nEU\tEUR\t0.20\nJP\tJPY\t0.10\n";

const PRICES_JSON: &str = r#"{
  "currency": "USD",
  "updated": "2026-01-01",
  "skus": [
    { "sku": "mug", "unitPrice": 500, "tags": ["kitchen", "gift"] },
    { "sku": "tee", "unitPrice": 2400, "sizes": { "s": true, "m": true, "l": false } }
  ],
  "discounts": null
}
"#;

const LOGO_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="160" height="96" viewBox="0 0 160 96">
  <rect width="160" height="96" rx="16" fill="#f6821f"/>
  <text x="80" y="58" font-family="sans-serif" font-size="28" font-weight="700" fill="#fff" text-anchor="middle">checkout</text>
</svg>
"##;

/// A 48 px orange dot, as a data URL standing in for a raw-file URL.
const DOT_PNG: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAADAAAAAwCAYAAABXAvmHAAAAl0lEQVR42u3ayw2AMAwE0XRCrxTNFSpACeRj72YscZ93A5tSGKO5zuNueSSj02F6w8Mgo8OXQmbHT0OsCp8CiYofgoiO70ZIA7LE/0Jki/+MkAZkjW9GSAOyx1cRACIBKvGvCAAAAAAAAEAawLsQgE2+Cfw/KdlKsBsy3M7tu9yVX69bHDgsTkw2Rz6LM6vNodvmVwOmcx5oqXAyP2ogxgAAAABJRU5ErkJggg==";

/// A 1.5 s test pattern (VP9, 160×90), standing in for a video's raw URL.
const CLIP_WEBM: &str = "data:video/webm;base64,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";

const CHIME: &str = "data:audio/wav;base64,UklGRuQSAABXQVZFZm10IBAAAAABAAEAQB8AAEAfAAABAAgAZGF0YcASAACAwNW1fVNMXXJ/i5+ysY1ULThzttW+h1hLWW99iJqvtJZfMjJmrNPFkV9LVmt7hpastZ5pNy5aoNDLnGZMUmh5hJOotaR0PyxPk8rQpm9OUGR3go+ktKp+RyxGhsPTsHhSTWB0gIygs66IUC49errUuYJWTFxxfomcsLGRWjE3bbDTwYxcTFhufIeYrbOZZTYyYaXQx5ZjTFVqeoWUqbShbzwvVpnLzKBrTlJmeIORpbSneUQuS43F0Kp0UU9jdYGNobKrg00uQ4C90rN9VU5fc3+LnbCvjFYxO3O00ruHWk1bcH2Ima6xlWA1Nmeq0MORYE1XbHuGlaqznGo6MlyezMibZ05UaXmEkqezo3RBMFGSx82lb1BSZXeCj6OyqH5JMEiGwM+ueFRQYXSAjJ+wrIhSMUB6uNC2glhOXnJ+iZuur5BcNDpurs++i15OWm58h5ersZhmOTVio83ElWROV2t6hZOnsp9wPzJXmMjJn2xQVGh4g5CksaV6RzFOjMLMqHRTUmR2gY2gsKqDTzJFgLvOsX1XUGBzf4qcrq2MWDQ+dLLOuYZbT11wfYiYrK+UYTg5aKjMwJBhT1ltfIWUqLGbaz41XZ3JxZpoUFZqeoSRpbGhdUQzU5LEyaNwUlRmd4KOobCmfkwzS4a9zKx5VVJjdYCLna6qh1Q1Q3q1zbSCWlBfcn6JmaytkF04PW+szLuLX1Bcb32Glqmvl2c8OWOiycGUZVFZbHuEkqawnnBCNlmXxcaebVJWaXmDj6Kvo3pJNVCMv8mndVVUZXaBjJ6uqINRNUiAuMuvfVhSYnR/ipusq4taOEF1sMu2hl1RXnF+h5eqrZNjOzxppsm9j2NRW258hZSmrppsQTlfnMbCmGlSWGt6g5CjrqB1RzdVkcHGoXFUVmh4go2grqV+TjdNhrrIqnlXVGR1gIucrKiHVjhGerPJsYJcU2FzfoiYqquPXztAb6rIuIphUl1wfYaVp62WaD88ZaDGvpNnU1pte4SRpK2ccUU5W5bCwpxuVFhqeYKOoa2iekw4Uou8xaV1V1Zmd4GMnaymg1M5S4C1x619WlRjdH+Jmaqpi1w7RHWtx7SGX1Rgcn6HlqirkmQ/P2ukxbqPZFRdb3yFk6WsmW1EPGGawr+Xa1VabHqDkKGsnnZKOliQvsKgcldYaXiCjZ6ro35ROlCFuMWoeVlWZXaAipuqpodYPEl7sMWvgV1VYnN+iJeoqY5hPkNwqMW1imJVX3F9hpSlq5VpQz9mn8K7kmhVXG57hJGiq5tySD1dlb6/m25XWmt5go6fq6B6TjxVirnCo3ZZWGh3gYucqqSDVjxNgLPDqn1cVmV1f4mYqKeKXT9HdqvDsYZgVmFyfoeVpqmRZkJDbKLCt45mVl9wfIWSo6qXbkdAYpm/vJZsV1xteoOPoKqddkw+Wo+6v55yWVpqeYGMnKmhf1M+UoW1waZ6W1hndoCKmailhlo/THuuwq2BX1dkdH+HlqanjWJCRnGmwbOJZFdhcn2Fk6OolGpGQ2idv7iRaVdeb3uEkKCpmnNLQF+Uu7yZb1lcbHqCjZ2pnntRP1eKtr+hdltaaXiBipqnooJYQFCAsMCofl5ZZnZ/iJempYpfQkp2qcCuhWJYY3N+hpSkp5BnRUZtob60jWdYYHF8hJGhqJZvSkNkmLy4lW1ZXm57g46eqJt3T0Fcjre8nHNbXGt5gYubp59/VkFUhbK+pHpdWmh3gImYpqOGXENOe6u+qoFhWWV1f4eVpKWNZEVKcqS+sIllWWNyfYWSoaaTbElGaZu7tZFqWmBwfISPn6eYc05EYZO4uZhwW15teoKMnKade1RDWYmzu593XVxqeIGKmaWgglpEU4CtvKZ+YFtndn+IlqSjiWFFTXemvKyFZFpldH6Gk6Kkj2hJSW6fu7GMaFpicn2EkJ+llXBNRmWWuLWUbltgb3uDjZylmndSRV6OtLibdF1ebHmBi5mlnn9YRVeFr7qiel9caneAiZajoYZfRlF7qbuogWNcZ3V/h5Oio4xmSU1zorqtiGdbZHN9hZGfpJJtTElqmriykGxcYnF8g46dpJd0UUdikrW1l3FdYG56goyapJt7VkdbibC4nXdfXmx5gYmXo56CXEdVgKu5pH5iXWl3f4eUoqGJY0lQd6S5qYVlXGZ1foaSoKKOakxMb523roxqXWRyfYSPnaOUcVBKZ5W1spNvXWJwe4OMm6OYeFVJYI2xtZl1X2BteoGKmKOcf1pIWYSst6B7YV9reICIlaGfhWFKVHymt6WBZF5odn+GkqChi2dMUHOgtqqIaF5mdH6FkJ2ikW5PTWyYta+PbV5kcnyDjZuilXVUS2SQsbKVcl9ib3uCi5iimXxZSl6IrbSceGFgbXmBiZahnIJfS1iAqLWhfmRfand/h5Ofn4hlTFN4orWnhGdfaHV+hZCeoI5rT1Bwm7Sri2tfZnN9hI6boZJyU01plLGvkXBgZHF8goyZoZd4WExijK6xmHVhYm96gYmWoJp/XUxchKmznntjYWx4gIiUn52FY01XfKS0o4FmYGp3f4aRnp6LaU9TdJ6zqIdqYGh1foSPnKCQb1NQbZexrI5uYGZzfIOMmaCUdldOZo+ur5RzYWRwe4KKl6CYfFtOYIiqsZp4Y2JueoGIlJ+agmFOW4Clsp9+ZmFseH+Gkp2diGdQVnigsqSEaWFqdn6Fj5yejW1SU3GZsKiKbWFndH2DjZqfkXNWUWqSrqyQcWJmcnyCi5eflXlaUGSLq66WdmNkcHuBiZWemH9fUF6EprCbe2VjbnmAh5Kdm4VlUVp8obChgWhia3d/hZCbnIpqU1Z1nK+lh2tiaXZ+hI6anY5wVlNula6pjW9iZ3R9g4uXnpN2WVJojqurknRkZnF7gomVnZZ8XlFih6etmHllZW96gYiTnZmCY1JdgKOunX5oZG14f4aQm5uHaFNZeZ2uoYRqY2t3foSOmpyMblZWcpetpYluY2l1fYOMmJyQdFlUbJGrqI9yZGhzfIKKlpyUel1TZoqoq5R3ZWZxe4GIk5yWf2JTYYOkrJl8Z2VveoCGkZuZhGdUXX2frJ6BamRteH+Fj5maiWxWWXaZrKKGbWRrdn6EjZibjXJZV3CUqqWMcWVpdH2Di5abkXdcVWqNqKiRdWZoc3yBiZSblHxhVWSHpKqWeWdncXqAh5Gal4JlVWCAoKubfmlmb3mAhY+ZmIZqV1x5m6qfg2xlbXh/hI2YmotvWVlzlqmiiW9ma3Z+g4uWmo91XFhtkKeljnNmaXR9gomUmpJ6YFdoiqSnk3dnaHJ7gYeSmpV/ZFdjg6Gpl3xpZ3B6gIaQmZeEaVhffZypnIFsZ295f4WOl5iIblpcd5eon4ZvZ213foOMlpmMc1xacZKnootyZ2t1fYKKlJmQeF9ZbIykpZB2aGp0fIGIkpmTfWNYZ4ahppR6aWlye4CGkJiVgWdZY4Cdp5h/a2hweoCFjpeWhmxaX3qZp5yDbmhueH+EjJaXinFcXXSUpqCIcWhtd36DipSYjXZfW2+OpKKNdGhrdX2CiJKYkHtjWmqJoaSReGpqc3yBh5CXk39mWmaDnqWVfGtpcnuAhY6XlYRrW2J9mqWZgW1pcHl/hIyVlohvXV94laWdhXBpbnh+g4uUl4t0X11ykKOfinNpbXZ9gomSl455Ylxti6GhjndqbHV8gYeQl5F9Zlxphp6jkntra3N7gIaPlpOBalxlgJujln9tanJ6gIWNlZSFbl5ie5ejmoNwanB5f4OLlJWJcmBgdZKinYdyam94foKJkpaMd2JfcY2hn4t1a212fYKIkJaPe2VebIieoZB5bGx1fIGGj5WRf2leaIObopN9bWxze4CFjZSTg21fZX2XopeBb2tyen+Ei5OUh3FgY3iToZqFcmtweX6DipKUinViYXSPoJyJdGtvd36CiJCVjXllYG+Knp6NeGxudn2Bh4+Uj31oYGuFm5+Re21tdHyAhY2UkYFsYGiAmKCUf29sc3uAhIuTkoVwYWV7lKCXg3Fscnp/g4qSk4h0Y2N2kJ+ahnRscHh+goiQlIt4ZWJyjJ2cindtb3d9gYePk418aGFuh5udjnpubnZ9gYaNk49/a2FrgpiekX1vbnR8gISMkpGDb2JofpWelIFxbXN7f4OKkZKGcmRmeZGel4RzbXJ5f4KIkJKJdmZkdY2cmYh2bnF4foKHj5KLemhjcYmbm4t5bnB3fYGGjZKOfmtjboSYnI98b292fICFjJKPgW5ka4CVnJJ/cW90e4CEipGQhHJlaHySnJWCc25zen+DiZCRh3VmZ3iOm5eGdW9yeX6Ch46RinloZXSKmpmJeG9xeH6Bho2RjHxrZXCGmJqMenBwd32BhYyRjn9uZW2ClZqPfXFwdnyAhIqQj4NxZmt+kpuSgXNwdXt/g4mPkIV0Z2l6j5qUhHVwdHp/goeOkIh3aWh2jJmWh3dwc3l+gYaNkIp7a2dziJeYinlxcnh+gYWMkIx+bmdwhJWYjXxycXd9gISKj42BcGdtgJOZkH9zcXZ8gIOJj46Ec2hrfJCZkoJ1cXV7f4KIjo+GdmpqeYyYlIV2cXR6f4KGjY+IemtpdYmXlYh5cXN5foGFi4+KfW5ocoWVlot7cnJ4fYGEio+Mf3BpcIKTl41+c3J3fYCDiY6NgnNpbn6Ql5CAdXJ2fH+DiI2OhXZqbHuNl5KDdnJ1e3+ChoyOh3lsa3iKlpOGeHJ0en6BhYuOiXtuanWHlJSJenN0eX6BhIqOin5wanKDkpWLfXRzeH2AhImNi4Fza3CAkJWNf3Vzd32Ag4iNjIN1bG59jZWPgnZzd3x/goaMjYV4bW16i5SRhHhzdnt/gYWLjYd7bmx3iJOSh3pzdXp+gYSKjYl9cGx0hZKTiXx0dHl+gISJjIqAc2xygpCTi351dHl9gIOHjIuCdW1wf46TjYB2dHh9gIKGi4uEd25vfIuTj4N4dHd8f4KFioyGem9ueYiSkIV5dHZ7f4GFiYyHfHFud4aRkYd7dXZ6foGEiIuJf3NudIOPkol9dnV6foCDh4uJgXVuc4CNkot/d3V5fYCChoqKg3dvcX2LkY2BeHV4fX+ChYqKhHlwcHuJkY6EeXV3fH+BhImLhntycHiGkI+Ge3Z3e3+BhIiKh35zcHaEj5CHfXZ3e36Ag4eKiIB1cHWBjZCJfnd2en6AgoaKiYJ3cHN/i5CLgHh2eX2AgoWJiYN5cXJ8iY+Mgnl2eX1/gYSIiYV7cnJ6h4+NhHt3eHx/gYSHiYZ9dHF4hY6Ohnx3eHt/gIOHiYd/dXF3goyOh354d3t+gIKGiYiBd3J1gIuOiX95d3p+gIKFiIiCeXJ0fomOioF6d3p9gIGEiIiEe3N0fIeNi4N7d3l9f4GEh4iFfHVzeoWMjIR8eHl8f4GDhoiGfnZzeYOLjIZ9eHl8f4CChYiGgHdzd4GKjId/eXh7foCChYeHgXl0dn+JjIiAenh7foCBhIeHgnt1dX2HjImCe3l6fX+Bg4aHhHx2dXyFi4qDfHl6fX+Bg4aHhH53dXqDioqEfXl6fX+AgoWHhX94dXmCiYuGfnp6fH+AgoSHhoB5dXiAiIuHgHp5fH6AgYSGhoJ7dnd+h4qIgXt6e36AgYOGhoN8d3d9hYqIgnx6e35/gYOFhoN9eHd8hImJg316e31/gIKFhoR/eXd7goiJhH56e31/gIKEhoWAend6gYeJhX97e31/gIGDhYWBe3d5f4aJhoB8e3x+gIGDhYWCfHh5foWIhoF8e3x+gIGChIWCfXl4fYSIh4J9e3x+f4CChIWDfnp4fIKHh4N+e3x+f4CCg4WEf3t5e4GGh4R/fHx9f4CBg4SEgHx5e4CFh4SAfHx9f4CBgoSEgXx5en+Eh4WBfXx9f4CBgoSEgn16en6DhoWBfXx9foCAgoOEgn57en2ChoWCfnx9fn+AgYOEg397en2BhYWDf319fn+AgYKDg4B8enyAhIWDf319fn+AgYKDg4F9e3yAhIWDgH19fn+AgYKDg4F+e3x/g4WEgX59fn+AgIGDg4F+fHx+goSEgX59fn+AgIGCg4J/fXx+gYSEgn99fn+AgIGCg4KAfXx+gYOEgn9+fn+AgIGBgoKAfnx9gIOEgoB+fn9/gICBgoKBfn19gIKDgoB/fn9/gICBgoKBf319f4GDgoF/fn9/gICBgYKBf359f4GCgoF/fn9/gICBgYGBgH5+f4GCgoGAf39/gICAgYGBgH9+f4CCgoGAf39/gICAgYGBgH9+f4CBgoGAf39/gICAgIGBgH9/f4CBgYGAf39/gICAgIGBgIB/f4CAgYGAgH+AgICAgICAgIB/f4CAgYGAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgIA=";
const CHIME_SIZE: u64 = 4844;

const RUNBOOK_PDF: &str = "data:application/pdf;base64,JVBERi0xLjQKMSAwIG9iago8PCAvVHlwZSAvQ2F0YWxvZyAvUGFnZXMgMiAwIFIgPj4KZW5kb2JqCjIgMCBvYmoKPDwgL1R5cGUgL1BhZ2VzIC9LaWRzIFszIDAgUl0gL0NvdW50IDEgPj4KZW5kb2JqCjMgMCBvYmoKPDwgL1R5cGUgL1BhZ2UgL1BhcmVudCAyIDAgUiAvTWVkaWFCb3ggWzAgMCA2MTIgNzkyXSAvQ29udGVudHMgNCAwIFIgL1Jlc291cmNlcyA8PCAvRm9udCA8PCAvRjEgNSAwIFIgPj4gPj4gPj4KZW5kb2JqCjQgMCBvYmoKPDwgL0xlbmd0aCAyMTcgPj4Kc3RyZWFtCkJUIC9GMSAyMCBUZiA1NiA3NjAgVGQgKENoZWNrb3V0IHJ1bmJvb2spIFRqIEVUCkJUIC9GMSAxMiBUZiA1NiA3MjAgVGQgKDEuIFJvbGwgYmFjayB0aGUgbGFzdCBkZXBsb3kuKSBUaiBFVApCVCAvRjEgMTIgVGYgNTYgNjk4IFRkICgyLiBDaGVjayBTdHJpcGUgd2ViaG9va3MuKSBUaiBFVApCVCAvRjEgMTIgVGYgNTYgNjc2IFRkICgzLiBQYWdlIHRoZSBvbi1jYWxsLikgVGogRVQKZW5kc3RyZWFtCmVuZG9iago1IDAgb2JqCjw8IC9UeXBlIC9Gb250IC9TdWJ0eXBlIC9UeXBlMSAvQmFzZUZvbnQgL0hlbHZldGljYSA+PgplbmRvYmoKeHJlZgowIDYKMDAwMDAwMDAwMCA2NTUzNSBmIAowMDAwMDAwMDA5IDAwMDAwIG4gCjAwMDAwMDAwNTggMDAwMDAgbiAKMDAwMDAwMDExNSAwMDAwMCBuIAowMDAwMDAwMjQxIDAwMDAwIG4gCjAwMDAwMDA1MDkgMDAwMDAgbiAKdHJhaWxlcgo8PCAvU2l6ZSA2IC9Sb290IDEgMCBSID4+CnN0YXJ0eHJlZgo1NzkKJSVFT0YK";
const RUNBOOK_PDF_SIZE: u64 = 762;

/// A small page for the opt-in HTML preview: it renders in a sandbox, so the script never runs.
const RECEIPT_HTML: &str = r#"<!doctype html>
<html>
  <head>
    <style>
      body { font: 14px/1.5 system-ui, sans-serif; margin: 32px; color: #1f2328; }
      h1 { font-size: 20px; margin: 0 0 12px; }
      table { border-collapse: collapse; }
      td { padding: 4px 16px 4px 0; border-bottom: 1px solid #ddd; }
    </style>
  </head>
  <body>
    <h1>Receipt #4821</h1>
    <table>
      <tr><td>Sticker pack</td><td>$4.00</td></tr>
      <tr><td>Tote bag</td><td>$18.00</td></tr>
      <tr><td><strong>Total</strong></td><td><strong>$22.00</strong></td></tr>
    </table>
    <script>document.body.textContent = "If you can read this, scripts ran.";</script>
  </body>
</html>
"#;

#[derive(Clone, Debug, PartialEq)]
enum FileValue {
    Text(String),
    Binary { size: u64, url: Option<String> },
}

/// A file's text, or a binary file's size and, when it can be shown, its raw URL.
type FileMap = Vec<(String, FileValue)>;

fn text(value: &str) -> FileValue {
    FileValue::Text(value.to_owned())
}

fn file_map<const N: usize>(items: [(&str, FileValue); N]) -> FileMap {
    items.into_iter().map(|(path, value)| (path.to_owned(), value)).collect()
}

fn get_file<'a>(files: &'a FileMap, path: &str) -> Option<&'a FileValue> {
    files.iter().find(|(name, _)| name == path).map(|(_, value)| value)
}

fn set_file(files: &mut FileMap, path: &str, value: FileValue) {
    if let Some(slot) = files.iter_mut().find(|(name, _)| name == path) {
        slot.1 = value;
    } else {
        files.push((path.to_owned(), value));
    }
}

fn checkout_main() -> FileMap {
    file_map([
        ("README.md", text(README)),
        ("package.json", text(PACKAGE_JSON)),
        ("wrangler.jsonc", text(WRANGLER)),
        (".github/workflows/test.yml", text(WORKFLOW)),
        ("docs/architecture.md", text(ARCHITECTURE)),
        ("docs/runbook.txt", text("If checkout is down, roll back the last deploy.\n")),
        ("src/index.ts", text(INDEX_TS)),
        ("src/routes/cart.ts", text(CART_TS)),
        ("src/routes/checkout.ts", text(CHECKOUT_TS)),
        ("src/lib/pricing.ts", text(PRICING_TS)),
        ("src/lib/stripe.ts", text(STRIPE_TS)),
        ("tests/pricing.test.ts", text(TEST_TS)),
        ("assets/receipt.png", FileValue::Binary { size: 48_213, url: None }),
        ("assets/dot.png", FileValue::Binary { size: 208, url: Some(DOT_PNG.to_owned()) }),
        ("assets/logo.svg", text(LOGO_SVG)),
        ("data/orders.csv", text(ORDERS_CSV)),
        ("data/regions.tsv", text(REGIONS_TSV)),
        ("data/prices.json", text(PRICES_JSON)),
        ("docs/runbook.pdf", FileValue::Binary { size: RUNBOOK_PDF_SIZE, url: Some(RUNBOOK_PDF.to_owned()) }),
        ("assets/chime.wav", FileValue::Binary { size: CHIME_SIZE, url: Some(CHIME.to_owned()) }),
        ("assets/clip.webm", FileValue::Binary { size: 4389, url: Some(CLIP_WEBM.to_owned()) }),
        ("public/receipt.html", text(RECEIPT_HTML)),
        ("patches/tax-by-region.patch", text(TAX_PATCH)),
        (
            "docs/launch.todo",
            text("[x] Cart and checkout routes\n[x] Stripe webhooks\n[ ] Refunds\n[ ] Load test at 10x traffic\n"),
        ),
    ])
}

fn checkout_feature() -> FileMap {
    let mut files = checkout_main();
    set_file(&mut files, "src/routes/webhooks.ts", text(WEBHOOKS_TS));
    set_file(&mut files, "src/lib/pricing.ts", text(PRICING_REGION_TS));
    files
}

// =============================================================================
// Repositories
// =============================================================================

#[derive(Clone, Debug)]
struct DemoRepo {
    info: Repo,
    /// Files per branch or tag. The first is the default branch.
    refs: Vec<(String, FileMap)>,
    tags: Vec<String>,
    commits: Vec<Commit>,
    tokens: Vec<Token>,
    /// Visible in the list, but the current token cannot open it.
    forbidden: bool,
}

fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as i64
}

fn hours_ago(now: i64, hours: f64) -> String {
    iso_from_millis(now - (hours * 3_600_000.0) as i64)
}

/// A stable 40-character hash from a seed.
fn hash_of(seed: &str) -> String {
    let mut h: i32 = 2_166_136_261u32 as i32;
    let mut out = String::new();
    let mut round = 0;
    while out.len() < 40 {
        for ch in format!("{seed}:{round}").chars() {
            h = (h ^ (ch as i32)).wrapping_mul(16_777_619);
        }
        out.push_str(&format!("{:08x}", h as u32));
        round += 1;
    }
    out.truncate(40);
    out
}

fn messages() -> [((&'static str, &'static str), &'static str); 10] {
    [
        (
            AGENT,
            "Add Stripe webhook route\n\nThe run verified signatures against the test key and added a route\nfor checkout.session.completed.",
        ),
        (CI, "Record test results for run 42"),
        (MAYA, "Explain the payment flow in the architecture notes"),
        (DEPS, "Bump hono from 4.5.11 to 4.6.0"),
        (AGENT, "Price carts in cents to avoid rounding errors"),
        (DEVON, "Add the checkout route"),
        (PRIYA, "Add a runbook"),
        (AGENT, "Split routes into one file each"),
        (CI, "Record test results for run 41"),
        (MAYA, "Write the README"),
    ]
}

fn history(now: i64, repo: &str, count: usize) -> Vec<Commit> {
    let messages = messages();
    let start = i32::from_str_radix(&hash_of(repo)[..4], 16).unwrap_or(0) % 200;
    let mut commits = Vec::with_capacity(count);
    for i in 0..count {
        let (who, message) = messages[i % messages.len()];
        let hash = hash_of(&format!("{repo}/{i}"));
        let message = if i < messages.len() {
            message.to_owned()
        } else {
            format!("{} (earlier)", message.split('\n').next().unwrap_or(""))
        };
        commits.push(Commit {
            hash,
            message,
            author: person(who),
            committer: Some(person(who)),
            parents: if i + 1 == count { vec![] } else { vec![hash_of(&format!("{repo}/{}", i + 1))] },
            committed_at: Timestamp::iso(hours_ago(now, 1.0 + f64::from(start) * 0.7 + i as f64 * 7.0)),
            authored_at: None,
        });
    }
    commits
}

fn tokens(now: i64, repo: &str) -> Vec<Token> {
    vec![
        Token {
            id: format!("tok_{}", &hash_of(&format!("{repo}a"))[..12]),
            scope: TokenScope::Read,
            state: TokenState::Active,
            created_at: Timestamp::iso(hours_ago(now, 3.0)),
            expires_at: Timestamp::iso(hours_ago(now, -0.9)),
        },
        Token {
            id: format!("tok_{}", &hash_of(&format!("{repo}b"))[..12]),
            scope: TokenScope::Write,
            state: TokenState::Active,
            created_at: Timestamp::iso(hours_ago(now, 20.0)),
            expires_at: Timestamp::iso(hours_ago(now, -4.0)),
        },
        Token {
            id: format!("tok_{}", &hash_of(&format!("{repo}c"))[..12]),
            scope: TokenScope::Read,
            state: TokenState::Expired,
            created_at: Timestamp::iso(hours_ago(now, 80.0)),
            expires_at: Timestamp::iso(hours_ago(now, 79.0)),
        },
        Token {
            id: format!("tok_{}", &hash_of(&format!("{repo}d"))[..12]),
            scope: TokenScope::Write,
            state: TokenState::Revoked,
            created_at: Timestamp::iso(hours_ago(now, 200.0)),
            expires_at: Timestamp::iso(hours_ago(now, 190.0)),
        },
    ]
}

fn remote(namespace: &str, repo: &str) -> String {
    format!("https://demo-account.artifacts.cloudflare.net/git/{namespace}/{repo}.git")
}

fn simple_repo(
    now: i64,
    namespace: &str,
    name: &str,
    description: &str,
    files: FileMap,
    source: Option<&str>,
    commit_count: usize,
) -> DemoRepo {
    let log = history(now, name, commit_count);
    DemoRepo {
        info: Repo {
            name: name.to_owned(),
            namespace: Some(namespace.to_owned()),
            description: Some(description.to_owned()),
            default_branch: Some("main".into()),
            last_push_at: log.first().and_then(|commit| commit.committed_at.to_iso()),
            remote: Some(remote(namespace, name)),
            source: source.map(str::to_owned),
        },
        refs: vec![("main".into(), files)],
        tags: vec![],
        commits: log,
        tokens: tokens(now, name),
        forbidden: false,
    }
}

/// The API's limits, as `maxLength` in `POST /repos`.
const NAME_MAX: usize = 256;
const DESCRIPTION_MAX: usize = 1024;

fn pad(start: &str, filler: &str, length: usize) -> String {
    let mut out = String::from(start);
    while out.len() < length {
        out.push_str(filler);
    }
    out.truncate(length);
    out
}

fn longest_name() -> String {
    pad("agent-run-0207-checkout-flow-rewrite-with-stripe-webhooks-and-tax", "-retry-after-review", NAME_MAX)
}

fn longest_description() -> String {
    pad(
        "Scratch work from agent run 207: a rewrite of the checkout flow with Stripe webhooks, tax by region and a retry queue. ",
        "The agent kept a running log of what it tried, what failed and what it changed next, so this description goes on for a while. ",
        DESCRIPTION_MAX,
    )
}

fn seed_repos(now: i64) -> Vec<(String, Vec<DemoRepo>)> {
    let longest = longest_name();
    let agents = vec![
        {
            let mut repo = simple_repo(
                now,
                "acme-agents",
                "agent-checkout-app",
                "Checkout flow for the storefront, built by an agent",
                checkout_main(),
                None,
                46,
            );
            repo.refs = vec![
                ("main".into(), checkout_main()),
                ("feature/stripe-webhooks".into(), checkout_feature()),
                ("agent/run-42".into(), checkout_feature()),
                ("v1.0.0".into(), checkout_main()),
                ("v1.1.0".into(), checkout_main()),
            ];
            repo.tags = vec!["v1.0.0".into(), "v1.1.0".into()];
            repo
        },
        simple_repo(
            now,
            "acme-agents",
            "docs-starter",
            "An imported starter for docs sites",
            file_map([
                ("README.md", text("# Docs starter\n\nImported from GitHub. Edit `content/` and push.\n")),
                ("content/index.md", text("# Welcome\n\nThis is the home page.\n")),
                ("content/guides/install.md", text("# Install\n\nRun `npm install`.\n")),
                ("astro.config.mjs", text("export default {};\n")),
            ]),
            Some("https://github.com/example/docs-starter"),
            3,
        ),
        simple_repo(
            now,
            "acme-agents",
            "agent-run-0193",
            "Scratch work from agent run 193",
            file_map([
                ("notes.md", text("# Run 193\n\nThe agent tried three fixes; the second one passed.\n")),
                (
                    "patch.diff",
                    text(
                        "--- a/src/lib/pricing.ts\n+++ b/src/lib/pricing.ts\n@@ -10,3 +10,3 @@\n   const subtotal = items.reduce((sum, item) => sum + item.quantity * item.unitPrice, 0);\n-  const tax = subtotal * 0.08;\n+  const tax = Math.round(subtotal * 0.08);\n   return { subtotal, tax, total: subtotal + tax };\n",
                    ),
                ),
            ]),
            None,
            3,
        ),
        {
            let mut repo =
                simple_repo(now, "acme-agents", "empty-repo", "Created, not pushed to yet", FileMap::new(), None, 0);
            repo.info.last_push_at = None;
            repo.info.source = None;
            repo
        },
        simple_repo(
            now,
            "acme-agents",
            &longest,
            &longest_description(),
            file_map([(
                "README.md",
                text("# The longest name\n\n256 characters of name and 1,024 of description, the API's limits.\n"),
            )]),
            None,
            3,
        ),
        simple_repo(
            now,
            "acme-agents",
            "x",
            "",
            file_map([("README.md", text("# x\n\nThe shortest name, and no description.\n"))]),
            None,
            3,
        ),
        {
            let mut repo = simple_repo(
                now,
                "acme-agents",
                "locked-repo",
                "You can see it in the list, but not open it",
                file_map([("README.md", text("secret"))]),
                None,
                3,
            );
            repo.forbidden = true;
            repo
        },
    ];
    let sites = vec![
        simple_repo(
            now,
            "acme-sites",
            "marketing-site",
            "The public marketing site",
            file_map([
                ("README.md", text("# Marketing site\n\nPages live in `src/pages`.\n")),
                ("src/pages/index.astro", text("---\nconst title = 'Acme';\n---\n<h1>{title}</h1>\n")),
                ("src/pages/pricing.astro", text("<h1>Pricing</h1>\n")),
                ("public/favicon.svg", text("<svg xmlns='http://www.w3.org/2000/svg'/>\n")),
            ]),
            None,
            12,
        ),
        simple_repo(
            now,
            "acme-sites",
            "blog",
            "Posts, one Markdown file each",
            file_map([
                ("README.md", text("# Blog\n\nOne post per file in [posts](posts/).\n")),
                ("posts/hello.md", text("# Hello\n\nThe first post.\n")),
                ("posts/launch.md", text("# We launched\n\n**It went well.**\n")),
            ]),
            None,
            5,
        ),
    ];
    vec![("acme-agents".into(), agents), ("acme-sites".into(), sites)]
}

// =============================================================================
// The demo API
// =============================================================================

/// How the demo API behaves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DemoMode {
    #[default]
    Normal,
    Slow,
    Fails,
    OlderFail,
}

pub const DEMO_NAMESPACES: [&str; 2] = ["acme-agents", "acme-sites"];

/// The hash of a demo repository's commit, newest first from 0, for links into the demo.
pub fn demo_commit_hash(repo: &str, index: usize) -> String {
    hash_of(&format!("{repo}/{index}"))
}

/// The made-up repositories and the actions on them.
#[derive(Clone, Debug)]
pub struct DemoApi {
    fallback: String,
    mode: DemoMode,
    now: i64,
    store: Vec<(String, Vec<DemoRepo>)>,
}

impl Default for DemoApi {
    fn default() -> DemoApi {
        DemoApi::new(DEMO_NAMESPACES[0], DemoMode::Normal)
    }
}

impl DemoApi {
    pub fn new(namespace: impl Into<String>, mode: DemoMode) -> DemoApi {
        let now = now_ms();
        DemoApi { fallback: namespace.into(), mode, now, store: seed_repos(now) }
    }

    pub fn namespace(&self) -> &str {
        &self.fallback
    }

    pub fn mode(&self) -> DemoMode {
        self.mode
    }

    /// Puts the made-up repositories back as they started.
    pub fn reset_demo_data(&mut self) {
        self.now = now_ms();
        self.store = seed_repos(self.now);
    }

    pub fn repos(&self, namespaces: &[String], offset: usize, query: &str) -> Result<Page<Repo>, ArtifactsError> {
        self.outage()?;
        let term = query.trim().to_lowercase();
        let wanted: Vec<String> = if namespaces.is_empty() { vec![self.fallback.clone()] } else { namespaces.to_vec() };
        let mut matches: Vec<Repo> = wanted
            .iter()
            .flat_map(|name| self.repos_in(name).iter().map(|repo| repo.info.clone()))
            .filter(|repo| {
                term.is_empty()
                    || repo.name.to_lowercase().contains(&term)
                    || repo.description.as_deref().unwrap_or("").to_lowercase().contains(&term)
            })
            .collect();
        // Across namespaces, newest push first, as a merged list would come back.
        if wanted.len() > 1 {
            matches
                .sort_by(|a, b| b.last_push_at.as_deref().unwrap_or("").cmp(a.last_push_at.as_deref().unwrap_or("")));
        }
        let total = matches.len();
        let page: Vec<Repo> = matches.drain(..).skip(offset).take(4).collect();
        let has_more = offset + page.len() < total;
        Ok(Page::new(page).has_more(has_more).total_count(total))
    }

    pub fn repo(&self, namespace: &str, repo: &str) -> Result<Repo, ArtifactsError> {
        self.outage()?;
        Ok(self.repo_named(repo, namespace)?.info.clone())
    }

    pub fn refs(&self, namespace: &str, repo: &str) -> Result<Refs, ArtifactsError> {
        self.outage()?;
        let found = self.repo_named(repo, namespace)?;
        let names: Vec<String> = found.refs.iter().map(|(name, _)| name.clone()).collect();
        let tags = &found.tags;
        let hash_for = |name: &str| hash_of(&format!("{repo}@{name}"));
        Ok(Refs {
            default_branch: names.first().cloned().filter(|_| !found.commits.is_empty()),
            branches: names
                .iter()
                .filter(|name| !tags.contains(name))
                .map(|name| RefEntry { name: name.clone(), hash: hash_for(name) })
                .collect(),
            tags: tags.iter().map(|name| RefEntry { name: name.clone(), hash: hash_for(name) }).collect(),
        })
    }

    pub fn tree(
        &self,
        namespace: &str,
        repo: &str,
        git_ref: &str,
        path: &str,
    ) -> Result<Vec<TreeEntry>, ArtifactsError> {
        self.outage()?;
        let files = files_at(self.repo_named(repo, namespace)?, git_ref)?;
        let entries = tree_at(files, path);
        if !path.is_empty() && entries.is_empty() {
            return Err(ArtifactsError::new(format!("404 Not Found: there is no folder {path}.")));
        }
        Ok(entries)
    }

    pub fn file(&self, namespace: &str, repo: &str, git_ref: &str, path: &str) -> Result<FileData, ArtifactsError> {
        self.outage()?;
        let files = files_at(self.repo_named(repo, namespace)?, git_ref)?;
        let Some(value) = get_file(files, path) else {
            return Err(ArtifactsError::new(format!("404 Not Found: there is no file {path}.")));
        };
        Ok(match value {
            FileValue::Text(contents) => FileData {
                path: path.to_owned(),
                file: FileContents { contents: contents.clone() },
                size: Some(contents.len() as u64),
                ..FileData::default()
            },
            FileValue::Binary { size, url } => FileData {
                path: path.to_owned(),
                file: FileContents::default(),
                is_binary: true,
                size: Some(*size),
                url: url.clone(),
                ..FileData::default()
            },
        })
    }

    pub fn paths(&self, namespace: &str, repo: &str, git_ref: &str) -> Result<Vec<String>, ArtifactsError> {
        self.outage()?;
        let files = files_at(self.repo_named(repo, namespace)?, git_ref)?;
        let mut paths: Vec<String> = files.iter().map(|(path, _)| path.clone()).collect();
        paths.sort();
        Ok(paths)
    }

    pub fn commits(
        &self,
        namespace: &str,
        repo: &str,
        _git_ref: &str,
        offset: usize,
    ) -> Result<Page<Commit>, ArtifactsError> {
        self.outage()?;
        if self.mode == DemoMode::OlderFail && offset > 0 {
            return Err(ArtifactsError::new("504 Gateway Timeout: older commits took too long."));
        }
        let log = &self.repo_named(repo, namespace)?.commits;
        let items: Vec<Commit> = log.iter().skip(offset).take(10).cloned().collect();
        let has_more = offset + 10 < log.len();
        Ok(Page::new(items).has_more(has_more))
    }

    pub fn commit(&self, namespace: &str, repo: &str, hash: &str) -> Result<CommitDetail, ArtifactsError> {
        self.outage()?;
        let found = self.repo_named(repo, namespace)?;
        let Some(index) = found.commits.iter().position(|commit| commit.hash == hash) else {
            return Err(ArtifactsError::new(format!("404 Not Found: no commit {}.", short(hash))));
        };
        Ok(CommitDetail {
            commit: found.commits[index].clone(),
            files: Some(touched(found, index)),
            ..CommitDetail::default()
        })
    }

    pub fn commit_diff(&self, namespace: &str, repo: &str, hash: &str) -> Result<CommitDiff, ArtifactsError> {
        self.outage()?;
        let found = self.repo_named(repo, namespace)?;
        let Some(index) = found.commits.iter().position(|commit| commit.hash == hash) else {
            return Err(ArtifactsError::new(format!("404 Not Found: no commit {}.", short(hash))));
        };
        let commit = &found.commits[index];
        let files = files_at(found, "")?;
        let parent = commit.parents.first().cloned();
        let changes = touched(found, index)
            .into_iter()
            .filter_map(|change| {
                let now = get_file(files, &change.path);
                let was = match now {
                    Some(FileValue::Text(text)) => Some(FileValue::Text(earlier(text, index))),
                    other => other.cloned(),
                };
                match change.status {
                    ChangeStatus::Added => diff_file(&change.path, None, now),
                    ChangeStatus::Deleted => diff_file(&change.path, now, None),
                    _ => diff_file(&change.path, was.as_ref(), now),
                }
            })
            .collect();
        Ok(CommitDiff { commit: commit.clone(), parent, files: changes, ..CommitDiff::default() })
    }

    pub fn compare(
        &self,
        namespace: &str,
        repo: &str,
        base: &str,
        head: &str,
        mode: CompareMode,
    ) -> Result<CompareDiff, ArtifactsError> {
        self.outage()?;
        let found = self.repo_named(repo, namespace)?;
        if found.commits.is_empty() {
            return Err(ArtifactsError::new("Nothing to compare").code(ErrorCode::NotFound));
        }
        let before = files_at(found, base)?;
        let after = files_at(found, head)?;
        let mut paths: Vec<String> = before.iter().chain(after.iter()).map(|(path, _)| path.clone()).collect();
        paths.sort();
        paths.dedup();
        let files: Vec<DiffFile> = paths
            .into_iter()
            .filter_map(|path| diff_file(&path, get_file(before, &path), get_file(after, &path)))
            .collect();
        let log = &found.commits;
        let tip = |git_ref: &str| {
            log.iter().find(|commit| commit.hash == git_ref).cloned().unwrap_or_else(|| {
                let mut commit = log[0].clone();
                if !git_ref.is_empty() {
                    commit.hash = hash_of(&format!("{repo}@{git_ref}"));
                }
                commit
            })
        };
        let ahead: Vec<Commit> = if files.is_empty() { vec![] } else { log.iter().take(2).rev().cloned().collect() };
        let branch = mode == CompareMode::Branch;
        Ok(CompareDiff {
            base: tip(base),
            head: tip(head),
            files,
            merge_base: if branch { log.get(2).or(log.first()).cloned() } else { None },
            base_tip: branch.then(|| tip(base)),
            commits: branch.then_some(ahead),
            ..CompareDiff::default()
        })
    }

    pub fn tokens(&self, namespace: &str, repo: &str) -> Result<Page<Token>, ArtifactsError> {
        self.outage()?;
        Ok(Page::new(self.repo_named(repo, namespace)?.tokens.clone()))
    }

    pub fn create_repo(&mut self, input: &CreateRepoInput) -> Result<Repo, ArtifactsError> {
        let namespace = if input.namespace.is_empty() { self.fallback.clone() } else { input.namespace.clone() };
        if self.repos_in(&namespace).iter().any(|repo| repo.info.name == input.name) {
            return Err(ArtifactsError::new(format!("409 Conflict: {} already exists.", input.name)));
        }
        let imported = input.mode == CreateMode::Import;
        let files = if imported {
            file_map([(
                "README.md",
                text(&format!("# {}\n\nImported from {}.\n", input.name, input.url.as_deref().unwrap_or(""))),
            )])
        } else {
            FileMap::new()
        };
        let mut repo = simple_repo(
            self.now,
            &namespace,
            &input.name,
            input.description.as_deref().unwrap_or(""),
            files,
            input.url.as_deref(),
            usize::from(imported),
        );
        if !imported {
            repo.info.last_push_at = None;
        }
        let info = repo.info.clone();
        self.namespace_mut(&namespace).push(repo);
        Ok(info)
    }

    pub fn fork_repo(&mut self, source: &str, name: &str, namespace: &str) -> Result<Repo, ArtifactsError> {
        let namespace = if namespace.is_empty() { self.fallback.clone() } else { namespace.to_owned() };
        if self.repos_in(&namespace).iter().any(|repo| repo.info.name == name) {
            return Err(ArtifactsError::new(format!("409 Conflict: {name} already exists.")));
        }
        let mut fork = self.repo_named(source, &namespace)?.clone();
        fork.info.name = name.to_owned();
        fork.info.source = Some(format!("{namespace}/{source}"));
        fork.info.remote = Some(remote(&namespace, name));
        fork.tokens.clear();
        let info = fork.info.clone();
        self.namespace_mut(&namespace).push(fork);
        Ok(info)
    }

    pub fn delete_repo(&mut self, name: &str, namespace: &str) -> Result<(), ArtifactsError> {
        let namespace = if namespace.is_empty() { self.fallback.clone() } else { namespace.to_owned() };
        self.namespace_mut(&namespace).retain(|repo| repo.info.name != name);
        Ok(())
    }

    /// Demo only: a fake token, never a real one.
    pub fn create_token(&mut self, repo: &str, scope: TokenScope, namespace: &str) -> Result<NewToken, ArtifactsError> {
        let namespace = if namespace.is_empty() { self.fallback.clone() } else { namespace.to_owned() };
        let now = now_ms();
        let plaintext = format!("art_v2_demo_{}", &hash_of(&format!("{repo}{now}"))[..24]);
        let expires_at = Timestamp::iso(iso_from_millis(now + 3_600_000));
        let token = NewToken { plaintext: plaintext.clone(), scope, expires_at: expires_at.clone() };
        let found = self.repo_named_mut(repo, &namespace)?;
        found.tokens.insert(
            0,
            Token {
                id: format!("tok_{}", &plaintext[12..24]),
                scope,
                state: TokenState::Active,
                created_at: Timestamp::iso(iso_from_millis(now)),
                expires_at,
            },
        );
        Ok(token)
    }

    pub fn revoke_token(&mut self, repo: &str, id: &str, namespace: &str) -> Result<(), ArtifactsError> {
        let namespace = if namespace.is_empty() { self.fallback.clone() } else { namespace.to_owned() };
        let found = self.repo_named_mut(repo, &namespace)?;
        if let Some(token) = found.tokens.iter_mut().find(|token| token.id == id) {
            token.state = TokenState::Revoked;
        }
        Ok(())
    }

    /// Loads every resource the block reads for `location`.
    pub fn load(&self, location: Option<&Location>, options: &ArtifactsOptions) -> ArtifactsData {
        let mut data = ArtifactsData {
            repos: match self.repos(&options.namespaces, 0, "") {
                Ok(page) => ListResource::ready(page),
                Err(error) => ListResource::failed(error),
            },
            ..ArtifactsData::default()
        };
        let Some(Location::Repo(location)) = location else {
            return data;
        };
        let namespace = location.namespace.clone().unwrap_or_else(|| self.fallback.clone());
        let repo = &location.repo;
        data.repo = resource(self.repo(&namespace, repo));
        data.refs = resource(self.refs(&namespace, repo));
        match location.tab {
            Tab::Files => {
                let tree = self.tree(&namespace, repo, &location.git_ref, &location.path);
                let readme = tree.as_ref().ok().and_then(|entries| find_readme(entries));
                let readme_path = readme.map(|name| join_path(&location.path, &name));
                let path = location.file.clone().or(readme_path);
                data.file = match path {
                    Some(path) => resource(self.file(&namespace, repo, &location.git_ref, &path)),
                    None => Resource::loading(),
                };
                data.tree = resource(tree);
                data.paths = resource(self.paths(&namespace, repo, &location.git_ref));
            }
            Tab::Commits => {
                data.commits = list(self.commits(&namespace, repo, &location.git_ref, 0));
                if let Some(hash) = &location.commit {
                    data.commit = resource(self.commit(&namespace, repo, hash));
                    data.commit_diff = resource(self.commit_diff(&namespace, repo, hash));
                }
            }
            Tab::Compare => {
                if location.base != location.head {
                    data.compare =
                        resource(self.compare(&namespace, repo, &location.base, &location.head, location.compare_mode));
                }
            }
            Tab::Tokens => {
                data.tokens = list(self.tokens(&namespace, repo));
            }
        }
        data
    }

    fn outage(&self) -> Result<(), ArtifactsError> {
        if self.mode == DemoMode::Fails {
            return Err(ArtifactsError::new("503 Service Unavailable: the demo API is switched off."));
        }
        Ok(())
    }

    fn repos_in(&self, namespace: &str) -> &[DemoRepo] {
        let name = if namespace.is_empty() { self.fallback.as_str() } else { namespace };
        self.store.iter().find(|(key, _)| key == name).map_or(&[], |(_, repos)| repos.as_slice())
    }

    fn namespace_mut(&mut self, namespace: &str) -> &mut Vec<DemoRepo> {
        let name = if namespace.is_empty() { self.fallback.clone() } else { namespace.to_owned() };
        if let Some(index) = self.store.iter().position(|(key, _)| key == &name) {
            return &mut self.store[index].1;
        }
        self.store.push((name, Vec::new()));
        let last = self.store.len() - 1;
        &mut self.store[last].1
    }

    fn repo_named(&self, name: &str, namespace: &str) -> Result<&DemoRepo, ArtifactsError> {
        let Some(repo) = self.repos_in(namespace).iter().find(|repo| repo.info.name == name) else {
            return Err(ArtifactsError::new(format!("404 Not Found: there is no repository named {name}.")));
        };
        if repo.forbidden {
            return Err(
                ArtifactsError::new(format!("403 Forbidden: your token can't read {name}.")).code(ErrorCode::Forbidden)
            );
        }
        Ok(repo)
    }

    fn repo_named_mut(&mut self, name: &str, namespace: &str) -> Result<&mut DemoRepo, ArtifactsError> {
        let allowed =
            self.repos_in(namespace).iter().find(|repo| repo.info.name == name).is_some_and(|repo| !repo.forbidden);
        if !allowed {
            let exists = self.repos_in(namespace).iter().any(|repo| repo.info.name == name);
            return Err(if exists {
                ArtifactsError::new(format!("403 Forbidden: your token can't read {name}.")).code(ErrorCode::Forbidden)
            } else {
                ArtifactsError::new(format!("404 Not Found: there is no repository named {name}."))
            });
        }
        let ns = if namespace.is_empty() { self.fallback.clone() } else { namespace.to_owned() };
        let index = self.store.iter().position(|(key, _)| key == &ns).unwrap_or(0);
        self.store[index]
            .1
            .iter_mut()
            .find(|repo| repo.info.name == name)
            .ok_or_else(|| ArtifactsError::new("404 Not Found"))
    }
}

fn resource<T>(result: Result<T, ArtifactsError>) -> Resource<T> {
    match result {
        Ok(data) => Resource::ready(data),
        Err(error) => Resource::failed(error),
    }
}

fn list<T>(result: Result<Page<T>, ArtifactsError>) -> ListResource<T> {
    match result {
        Ok(page) => ListResource::ready(page),
        Err(error) => ListResource::failed(error),
    }
}

fn short(hash: &str) -> &str {
    &hash[..hash.len().min(7)]
}

fn join_path(folder: &str, name: &str) -> String {
    if folder.is_empty() { name.to_owned() } else { format!("{folder}/{name}") }
}

fn parent_path(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

fn base_name(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, name)| name)
}

fn is_readme(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower == "readme" || lower == "readme.md" || lower == "readme.markdown" || lower == "readme.txt"
}

fn find_readme(entries: &[TreeEntry]) -> Option<String> {
    entries
        .iter()
        .find(|entry| entry.kind == TreeEntryType::Blob && is_readme(&entry.name))
        .map(|entry| entry.name.clone())
}

/// Files at a branch or tag; a commit hash shows the default branch.
fn files_at<'a>(repo: &'a DemoRepo, git_ref: &'a str) -> Result<&'a FileMap, ArtifactsError> {
    let wanted = if git_ref.is_empty() { repo.refs.first().map_or("", |(name, _)| name.as_str()) } else { git_ref };
    if let Some((_, files)) = repo.refs.iter().find(|(name, _)| name == wanted) {
        return Ok(files);
    }
    if repo.commits.iter().any(|commit| commit.hash == git_ref) {
        return repo
            .refs
            .first()
            .map(|(_, files)| files)
            .ok_or_else(|| ArtifactsError::new("The repository has no files."));
    }
    Err(ArtifactsError::new(format!("There is no branch, tag or commit named {git_ref}.")))
}

fn tree_at(files: &FileMap, folder: &str) -> Vec<TreeEntry> {
    let prefix = if folder.is_empty() { String::new() } else { format!("{folder}/") };
    let mut entries: Vec<TreeEntry> = Vec::new();
    for (path, _) in files {
        let Some(rest) = path.strip_prefix(&prefix) else {
            continue;
        };
        let (name, rest) = rest.split_once('/').map_or((rest, None), |(name, rest)| (name, Some(rest)));
        if !entries.iter().any(|entry| entry.name == name) {
            entries.push(TreeEntry {
                name: name.to_owned(),
                kind: if rest.is_some() { TreeEntryType::Tree } else { TreeEntryType::Blob },
                hash: None,
                mode: None,
            });
        }
    }
    entries.sort_by(|a, b| {
        let tree = (a.kind != TreeEntryType::Tree).cmp(&(b.kind != TreeEntryType::Tree));
        tree.then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    entries
}

/// Files a commit touched: made up, but stable per commit.
fn touched(repo: &DemoRepo, index: usize) -> Vec<ChangedFile> {
    let Some((_, files)) = repo.refs.first() else {
        return vec![];
    };
    let paths: Vec<&str> = files.iter().map(|(path, _)| path.as_str()).collect();
    if paths.is_empty() {
        return vec![];
    }
    let statuses = [ChangeStatus::Modified, ChangeStatus::Added, ChangeStatus::Modified, ChangeStatus::Deleted];
    let count = 1 + (index % 4);
    (0..count.min(paths.len()))
        .map(|n| ChangedFile {
            path: paths[(index + n * 3) % paths.len()].to_owned(),
            status: if index + 1 == repo.commits.len() {
                ChangeStatus::Added
            } else {
                statuses[(index + n) % statuses.len()]
            },
            old_path: None,
        })
        .collect()
}

/// A made-up earlier version of a text file: one line reworded, one missing.
fn earlier(text: &str, seed: usize) -> String {
    let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    let limit = lines.len().saturating_sub(1).max(1);
    let at = seed % limit;
    if let Some(line) = lines.get_mut(at)
        && let Some((start, end)) = first_word(line)
    {
        *line = format!("{}draft{}", &line[..start], &line[end..]);
    }
    let remove = (at + 3) % limit;
    if remove < lines.len() {
        lines.remove(remove);
    }
    lines.join("\n")
}

/// The byte range of the first `\w+` run in a line.
fn first_word(line: &str) -> Option<(usize, usize)> {
    let mut start = None;
    for (at, ch) in line.char_indices() {
        let word = ch.is_alphanumeric() || ch == '_';
        match (start, word) {
            (None, true) => start = Some(at),
            (Some(from), false) => return Some((from, at)),
            _ => {}
        }
    }
    start.map(|from| (from, line.len()))
}

fn diff_file(path: &str, before: Option<&FileValue>, after: Option<&FileValue>) -> Option<DiffFile> {
    if before == after {
        return None;
    }
    let status = match (before, after) {
        (None, _) => ChangeStatus::Added,
        (_, None) => ChangeStatus::Deleted,
        _ => ChangeStatus::Modified,
    };
    if matches!(before, Some(FileValue::Binary { .. })) || matches!(after, Some(FileValue::Binary { .. })) {
        let old = if before.is_none() { "/dev/null".to_owned() } else { format!("a/{path}") };
        let new = if after.is_none() { "/dev/null".to_owned() } else { format!("b/{path}") };
        return Some(DiffFile {
            path: path.to_owned(),
            status,
            kind: DiffFileKind::Binary,
            is_binary: true,
            patch: format!("diff --git a/{path} b/{path}\nBinary files {old} and {new} differ\n"),
            ..DiffFile::default()
        });
    }
    let old_text = before.and_then(|value| match value {
        FileValue::Text(text) => Some(text.as_str()),
        FileValue::Binary { .. } => None,
    });
    let new_text = after.and_then(|value| match value {
        FileValue::Text(text) => Some(text.as_str()),
        FileValue::Binary { .. } => None,
    });
    let old_text = old_text.unwrap_or("");
    let new_text = new_text.unwrap_or("");
    let diff = compute_diff(old_text, new_text);
    Some(DiffFile {
        path: path.to_owned(),
        status,
        kind: DiffFileKind::Text,
        additions: diff.additions,
        deletions: diff.deletions,
        patch: unified_patch(path, status, old_text, new_text),
        old_file: before.map(|_| DiffFileContents { contents: old_text.to_owned(), ..DiffFileContents::default() }),
        new_file: after.map(|_| DiffFileContents { contents: new_text.to_owned(), ..DiffFileContents::default() }),
        ..DiffFile::default()
    })
}

// =============================================================================
// A small line diff for the demo patches. Replace with the block's engine when
// it lands so the demos use the same hunks as Kumo.
// =============================================================================

#[derive(Clone, Copy, PartialEq, Eq)]
enum Op {
    Equal,
    Delete,
    Insert,
}

struct DiffResult {
    additions: u32,
    deletions: u32,
}

fn split_text(text: &str) -> (Vec<&str>, bool) {
    if text.is_empty() {
        return (vec![], false);
    }
    let mut lines: Vec<&str> = text.split('\n').collect();
    let missing = lines.last().is_some_and(|line| !line.is_empty());
    if !missing {
        lines.pop();
    }
    (lines, missing)
}

fn diff_ops(a: &[&str], b: &[&str]) -> Vec<Op> {
    let mut prefix = 0;
    while prefix < a.len() && prefix < b.len() && a[prefix] == b[prefix] {
        prefix += 1;
    }
    let mut suffix = 0;
    while suffix < a.len() - prefix && suffix < b.len() - prefix && a[a.len() - 1 - suffix] == b[b.len() - 1 - suffix] {
        suffix += 1;
    }
    let left = &a[prefix..a.len() - suffix];
    let right = &b[prefix..b.len() - suffix];
    let (n, m) = (left.len(), right.len());
    let mut table = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            table[i][j] =
                if left[i] == right[j] { table[i + 1][j + 1] + 1 } else { table[i + 1][j].max(table[i][j + 1]) };
        }
    }
    let mut ops = vec![Op::Equal; prefix];
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if left[i] == right[j] {
            ops.push(Op::Equal);
            i += 1;
            j += 1;
        } else if table[i + 1][j] >= table[i][j + 1] {
            ops.push(Op::Delete);
            i += 1;
        } else {
            ops.push(Op::Insert);
            j += 1;
        }
    }
    while i < n {
        ops.push(Op::Delete);
        i += 1;
    }
    while j < m {
        ops.push(Op::Insert);
        j += 1;
    }
    ops.extend(std::iter::repeat_n(Op::Equal, suffix));
    ops
}

fn compute_diff(old_text: &str, new_text: &str) -> DiffResult {
    let (old_lines, _) = split_text(old_text);
    let (new_lines, _) = split_text(new_text);
    let ops = diff_ops(&old_lines, &new_lines);
    let additions = ops.iter().filter(|op| **op == Op::Insert).count() as u32;
    let deletions = ops.iter().filter(|op| **op == Op::Delete).count() as u32;
    DiffResult { additions, deletions }
}

fn unified_patch(path: &str, status: ChangeStatus, old_text: &str, new_text: &str) -> String {
    let (old_lines, old_missing) = split_text(old_text);
    let (new_lines, new_missing) = split_text(new_text);
    let ops = diff_ops(&old_lines, &new_lines);
    let mut out = vec![format!("diff --git a/{path} b/{path}")];
    match status {
        ChangeStatus::Added => out.push("new file mode 100644".into()),
        ChangeStatus::Deleted => out.push("deleted file mode 100644".into()),
        ChangeStatus::Renamed => {
            out.push(format!("rename from {path}"));
            out.push(format!("rename to {path}"));
        }
        ChangeStatus::Modified => {}
    }
    let old_name = if status == ChangeStatus::Added { "/dev/null".to_owned() } else { format!("a/{path}") };
    let new_name = if status == ChangeStatus::Deleted { "/dev/null".to_owned() } else { format!("b/{path}") };
    let count = ops.len();
    let mut old_at = vec![0usize; count + 1];
    let mut new_at = vec![0usize; count + 1];
    for i in 0..count {
        old_at[i + 1] = old_at[i] + usize::from(ops[i] != Op::Insert);
        new_at[i + 1] = new_at[i] + usize::from(ops[i] != Op::Delete);
    }
    let mut hunks: Vec<Vec<String>> = Vec::new();
    let context = 3;
    let mut i = 0;
    while i < count {
        if ops[i] == Op::Equal {
            i += 1;
            continue;
        }
        let mut end = i;
        let mut scan = i;
        while scan < count {
            if ops[scan] != Op::Equal {
                end = scan + 1;
                scan += 1;
            } else if scan - end < 2 * context {
                scan += 1;
            } else {
                break;
            }
        }
        let from = i.saturating_sub(context);
        let to = (end + context).min(count);
        let old_lines_count = old_at[to] - old_at[from];
        let new_lines_count = new_at[to] - new_at[from];
        let old_start = if old_lines_count > 0 { old_at[from] + 1 } else { old_at[from] };
        let new_start = if new_lines_count > 0 { new_at[from] + 1 } else { new_at[from] };
        let mut lines = vec![format!("@@ -{old_start},{old_lines_count} +{new_start},{new_lines_count} @@")];
        for at in from..to {
            let (prefix, text, no_newline) = match ops[at] {
                Op::Equal => {
                    let index = new_at[at];
                    (' ', new_lines[index], new_missing && index + 1 == new_lines.len())
                }
                Op::Delete => {
                    let index = old_at[at];
                    ('-', old_lines[index], old_missing && index + 1 == old_lines.len())
                }
                Op::Insert => {
                    let index = new_at[at];
                    ('+', new_lines[index], new_missing && index + 1 == new_lines.len())
                }
            };
            lines.push(format!("{prefix}{text}"));
            if no_newline {
                lines.push("\\ No newline at end of file".into());
            }
        }
        hunks.push(lines);
        i = to;
    }
    if !hunks.is_empty() {
        out.push(format!("--- {old_name}"));
        out.push(format!("+++ {new_name}"));
        for hunk in hunks {
            out.extend(hunk);
        }
    }
    let mut patch = out.join("\n");
    patch.push('\n');
    patch
}
