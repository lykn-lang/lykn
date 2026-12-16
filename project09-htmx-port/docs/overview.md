# An htmx application in Lykn

*Target architecture for the port of htmx 4.0.2. The upstream example describes the real 4.0.2 browser contract. The Lykn package and its deployment paths are the intended end state.*

**The application can avoid writing JavaScript. The browser still runs JavaScript.** The server sends HTML with attributes such as `hx-get`. The browser downloads htmx as a script. That script interprets the attributes, makes HTTP requests with Fetch, and changes the document. In the Lykn version we will maintain that script's source in Lykn and serve the JavaScript emitted by the compiler. The browser runs the emitted script as ordinary JavaScript. TypeScript is optional for application authors and is never required in the browser.

The book does cover loading the script and says who can avoid writing JavaScript, in adjacent sections. The chapter's sample uses an older htmx release. The 4.0.2 installation and SSE instructions supply the browser behavior for this guide. [Hypermedia Systems, “Extending HTML As Hypermedia”](https://hypermedia.systems/extending-html-as-hypermedia/#_installing_and_using_htmx) · [htmx 4 documentation](https://four.htmx.org/docs/#installing-htmx) · [htmx 4 SSE extension](https://four.htmx.org/extensions/hx-sse/)

## What runs where

```mermaid
flowchart LR
    subgraph build["Build and release"]
        L["Lykn source<br/>htmx core, optional SSE, optional app behavior"]
        J["Generated JavaScript<br/>classic script or ES modules"]
        L -->|"Lykn compiler and packaging"| J
    end

    subgraph browser["Browser"]
        P["HTML document and DOM<br/>forms, links, hx-* attributes"]
        H["htmx JavaScript<br/>optional SSE and app code"]
        P -->|"clicks, submits, other DOM events"| H
        H -->|"targeted DOM updates"| P
    end

    subgraph hosted["Application origin"]
        A["Static assets<br/>JavaScript, CSS, images"]
        W["Web application server<br/>routes, sessions, templates, event streams"]
    end

    D["Data source<br/>database or separate JSON REST API"]

    J -->|"deploy versioned assets"| A
    P -->|"normal navigation or form submit"| W
    W -->|"full HTML document"| P
    A -->|"JavaScript download"| H
    A -->|"stylesheet download"| P
    H -->|"HTTP requests, including stream opens"| W
    W -->|"HTML fragments or SSE frames"| H
    W <-->|"server-side queries and commands"| D
```

The asset server and web application can be one process behind one host name. A Rust web service could render the templates and serve the compiled assets itself. If a separate Go service already owns the business data, the Rust service can call the Go REST API, receive JSON, and render HTML from it. The REST API can stay available for other clients. The browser's htmx traffic goes to the Rust service in this layout, and that service translates between browser-facing HTML and API-facing JSON.

| Piece | What it owns |
| --- | --- |
| Browser | HTML parsing, CSS rendering, the DOM, native links and forms, and executing scripts |
| htmx core in the browser | Reading `hx-*` attributes, dispatching requests, handling responses and events, updating the chosen DOM target, and coordinating navigation |
| Optional SSE extension in the browser | Reading a streaming HTTP response, applying unnamed HTML messages, dispatching named events, and managing reconnect and cleanup |
| Web application server | Sessions, authorization, input validation, business commands or API calls, page and fragment rendering, and the stream endpoint |
| Build and deployment | Compiling Lykn, staging package outputs, and placing the chosen scripts where the browser can reach them |

## What an HTML page loads

Here is a small job-status page using the **upstream 4.0.2 scripts**. In this example, the web server serves verified copies of those files under the illustrated asset URLs. Both deferred classic scripts run in document order, with core first. A page without streaming needs only the core script. The stylesheet belongs to the application. [htmx 4 installation](https://four.htmx.org/docs/#installing-htmx) · [SSE script installation](https://four.htmx.org/extensions/hx-sse/#installing)

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>Jobs</title>
  <link rel="stylesheet" href="/assets/app.css">
  <script defer src="/assets/htmx/4.0.2/htmx.js"></script>
  <script defer src="/assets/htmx/4.0.2/ext/hx-sse.js"></script>
</head>
<body>
  <h1>Jobs</h1>

  <form action="/jobs" method="get"
        hx-get="/jobs" hx-target="#job-results"
        hx-swap="innerHTML" hx-push-url="true">
    <label for="q">Find a job</label>
    <input id="q" name="q" type="search">
    <button type="submit">Search</button>
  </form>

  <section id="job-results" aria-label="Search results">
    <ul><li>Import complete</li></ul>
  </section>

  <p id="queue-status" hx-sse:connect="/jobs/events"
     hx-target="this" hx-swap="innerHTML" aria-live="polite">
    Queue status at page load
  </p>
</body>
</html>
```

The server renders the input value and initial results from the URL on real page loads. The form's ordinary `action` and `method` keep search working if the script is unavailable. In that case the browser navigates and renders a whole page, and the live region keeps its initial value until navigation or refresh. The `hx-*` attributes are instructions consumed by htmx when it loads. [htmx 4 forms and progressive enhancement](https://four.htmx.org/docs/#forms)

## One screen, three HTTP exchanges

```mermaid
sequenceDiagram
    participant B as Browser
    participant W as Web server
    participant D as Optional REST API
    B->>W: GET /jobs
    opt Separate API owns the data
        W->>D: HTTP request for jobs
        D-->>W: JSON
    end
    W-->>B: text/html full page with script tags
    B->>W: GET versioned scripts and CSS
    W-->>B: JavaScript and CSS
    B->>W: GET /jobs?q=import with HX-Request
    W-->>B: text/html results fragment
    Note over B: htmx updates the results and URL
    B->>W: GET /jobs/events accepting text/event-stream
    W-->>B: Open SSE response and first event
    W-->>B: More frames on the same response
    Note over B: htmx updates the status as frames arrive
```

| Exchange | Browser sends | Server returns | Browser does |
| --- | --- | --- | --- |
| Page navigation | `GET /jobs?q=import` from an address, a link, or a native form | Complete `text/html` document | Loads the document and its listed assets |
| Targeted search | The same GET via Fetch with `HX-Request: true` and the v4 targeted `HX-Request-Type: partial` | The results list, such as `<ul><li>Import complete</li></ul>` | Replaces the contents of `#job-results` and updates the URL |
| Status updates | A Fetch GET to `/jobs/events` with `text/event-stream` among accepted response types | A long-lived `text/event-stream` response with multiple frames | Updates the status region as each unnamed frame arrives |

These exchanges can overlap. The persistent connection opens when the status element is processed, and a search can run while it is open. A normal htmx write works like the targeted search from the browser's point of view, but sends a request body. The web server validates and authorizes the operation and can return updated HTML, a rendered form error, or a redirect instruction. In v4, error responses can swap by default, so make the intended target and error fragment explicit.

Keep each URL added to history capable of rendering a complete page. In v4, history restoration refetches a page from the server. Treat htmx headers as representation hints and run normal authorization on every request. If a shared URL can return a fragment or full page and responses are cacheable, vary the cache on each request header used to select the representation. [htmx 4 request headers, history, and caching](https://four.htmx.org/docs/#headers-status-codes)

### What the stream carries

An SSE response remains open after its response headers. Each event is a text frame followed by a blank line. These two unnamed frames would replace the status paragraph's contents in turn:

```text
id: 17
data: 2 jobs queued

id: 18
data: 1 job queued

```

For v4, the htmx SSE extension reads the Fetch response stream. Unnamed events take the normal HTML swap path. A frame with an `event:` name can dispatch a DOM event that app code or another htmx trigger handles. On a reconnect, a retained ID can be sent as `Last-Event-ID`. The server decides how to replay or recover from that cursor. Commands such as cancelling a job still use normal browser-to-server HTTP requests. The open stream carries updates in the other direction. At deployment, any proxy on that connection needs to let frames reach the browser incrementally.

There are two useful SSE shapes. The page above uses a persistent GET for updates that can happen independently of a click. An ordinary `hx-post` can also return a finite stream for an action such as generating a report. In that case the browser can show intermediate HTML before the response ends. v4 can release the request's controls and indicator while leaving the stream running. That distinction is part of port verification. [htmx 4 SSE usage, replay, and release](https://four.htmx.org/extensions/hx-sse/)

## What we eventually ship with Lykn

| App need | Intended Lykn delivery |
| --- | --- |
| Server-rendered pages with enhanced forms and links | Optional core package proposed as `@lykn/htmx`, with a classic browser script for direct inclusion or an ES module for apps that want imports |
| Live server updates | Explicitly opt into `@lykn/htmx/sse` or its matching browser asset. Core-only pages carry no SSE payload. |
| A small custom behavior | Write it in Lykn and compile it into an app asset. It can use the DOM and the eventual htmx API. Existing browser JavaScript can also use the supported API. |
| Local reactive bindings | The later `hx-live` port is a separate optional entrypoint. It does not participate in the core/SSE milestone. |

The classic integration should eventually be as simple as exchanging the upstream script files for the corresponding verified Lykn-generated assets. The final filenames and adapters are delivery decisions. An ES module consumer will have an explicit import route, with core and any selected extension connected to the same runtime instance. Typings describe that interface for tools and typed consumers.

Most templates use htmx without calling its JavaScript API. If a page needs to initialize a widget after a fragment arrives, its optional app module can subscribe to `htmx:after:process` or call `htmx.onLoad`. Classic consumers can address the browser's `window.htmx` global. Module consumers can use the explicit module interface. Inline `hx-on` handlers are JavaScript expressions. They are a separate choice from declarative attributes such as `hx-get`. [htmx 4 scripting and object API](https://four.htmx.org/docs/#client-side-scripting)

In the build environment, `lykn build` generates JavaScript and `lykn dist` stages package deliverables. Deployment puts the chosen browser files alongside the application's CSS and other static assets. A server that consumes prebuilt browser assets can simply serve them. The browser itself downloads JavaScript and CSS and has no reason to run the Lykn compiler or install npm packages.

For an app that sticks to templates, links, forms and streams, the application source can be server code, HTML and CSS with zero bespoke browser script. When a behavior earns its own client code, that can be a small Lykn module. The application remains responsible for its server contracts and the integrity of the HTML it emits. The port is responsible for implementing and verifying the client behavior behind those contracts.

The first complete delivery is core plus opt-in SSE against the frozen 4.0.2 reference. The project still has to prove browser activation in both formats, the actual package and optional imports, and equivalent behavior in a standalone example before asking downstream applications to rely on the port. [Lykn Project 09 plan](https://github.com/lykn-lang/lykn/blob/planning/project09-htmx-port/project-plan.md)
