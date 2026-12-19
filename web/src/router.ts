/**
 * The addresses of the sections: <site>/<topic>/<section>/. The site has a page for each
 * of them (see //tools/content_bundler:src/pages.rs), so they work on every static host.
 * Links inside of the app only change the address, and nothing is loaded again.
 *
 * All pages have a <base> element that leads to the top of the site. So all relative
 * addresses, here and in the content, begin there.
 */

/** The address of a section such as "vector/push", or of the start page if `path` is empty. */
export function addressOf(path: string): string {
  return path === "" ? "./" : path + "/";
}

/** The inverse of `addressOf`, or null if the address does not belong to the site. */
function pathOf(address: string): string | null {
  const top = new URL("./", document.baseURI).href;
  const page = address.replace(/[?#].*$/, "");
  return page.startsWith(top) ? page.slice(top.length).replace(/\/$/, "") : null;
}

/** The path that the address bar shows. */
export function currentPath(): string {
  // This is how the addresses looked in the first days: #section=vector/push
  const old = new URLSearchParams(location.hash.slice(1)).get("section");
  return old ?? pathOf(location.href) ?? "";
}

export function changeAddress(path: string, how: "push" | "replace"): void {
  if (how === "push") {
    history.pushState(null, "", addressOf(path));
  } else {
    history.replaceState(null, "", addressOf(path));
  }
}

/**
 * Calls `open` with the path when the student clicks on a link to another page of the
 * site. If it returns false, the browser follows the link itself.
 */
export function onLink(open: (path: string) => boolean): void {
  document.addEventListener("click", (event) => {
    const opensNewTab = event.ctrlKey || event.metaKey || event.shiftKey || event.altKey;
    const link = event.target instanceof Element ? event.target.closest("a") : null;
    if (link === null || opensNewTab || event.defaultPrevented) {
      return;
    }
    const path = pathOf(link.href);
    if (path !== null && open(path)) {
      event.preventDefault();
    }
  });
}
