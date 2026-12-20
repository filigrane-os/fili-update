# Proposal: Arrivage as a store? (to discuss, not implemented)

Today Arrivage is an update list: what is pending, by source, and one "Update All". The question is whether it should
also become the place where software is found and installed, like the Mac App Store's Updates tab grew from Software
Update. Two options.

## Option A: a store inside Arrivage

A sidebar with "Updates" (today's window), "Filigrane Apps" (the `fili-*` applications: icon, name, one line, a
screenshot, Install / Open / Remove) and "Search" (any xbps package, by name and description).

- Reads what exists already: the index of the Filigrane repository (`xbps-query -Rs`, `-R --show` for descriptions),
  the About data each application already ships (icon, tagline), the release notes link Arrivage already builds.
- Installing a package goes through the same root helper, with a new fixed verb (`install PKG`, `remove PKG`, names
  checked like `local`) and the same password window.
- Pros: one place for "what is on this computer and what can I add"; the channels and automatic updates sit next to it.
- Cons: Void has about 14 000 packages with terse descriptions and no screenshots; a real catalogue (curation,
  pictures, categories) is work that never ends, and a search that shows raw xbps names is no better than a terminal.
  The window grows from one list to three views; the binary and memory grow with it.

## Option B: keep Arrivage for updates, add a small "Filigrane Apps" page

Arrivage stays the updates application. It gains one page, reachable from the sidebar or the menu, listing only the
Filigrane applications (a curated list of about twenty, from the repository's `fili-apps` meta-package and the
`DISTRO_OPTIONAL_APPS` of the distribution) with Install / Open / Remove. Anything else stays with `xbps-install` and
Lia ("install GIMP" already works through the assistant).

- Pros: small and finished; it covers what Filigrane adds over Void (its own applications, the optional ones such as
  the extended display); every entry has a real icon, name and tagline already; no catalogue to curate beyond our own
  apps.
- Cons: not a general software centre; a user who wants a Void package still needs the terminal or Lia.

## Recommendation

Option B. It answers the real need (discover and add the Filigrane applications, especially the optional ones) with
data that already exists and stays within the weight budget, and it does not commit the project to curating Void.
If Option B shows people want more, the "Search" view of Option A can be added later on the same helper verbs.

Missing-structural-apps lists a "Logiciels" (software) application: Option B would cover it inside Arrivage rather
than as a separate application, by the extraction criteria (an app must be useful on its own, otherwise it merges).

Open questions: should removing a Filigrane application also remove its settings? Should "optional" apps be shown
first or apart? Does the page belong in the bar's Arrivage panel too?
