/**
 * Lets the web version work without an internet connection after the first visit.
 * The browser keeps a copy of the site, but the copy is used only if the server
 * cannot be reached. So students always get the newest version if they can.
 */
import { SITE_FILES } from "./site_files.js";

/** The parts of the service worker API that are used here. TypeScript's types for it exclude those of the page. */
interface ExtendableEvent extends Event {
  waitUntil(promise: Promise<unknown>): void;
}
interface FetchEvent extends ExtendableEvent {
  readonly request: Request;
  respondWith(response: Promise<Response>): void;
}
interface ServiceWorkerScope {
  addEventListener(type: "install" | "activate", listener: (event: ExtendableEvent) => void): void;
  addEventListener(type: "fetch", listener: (event: FetchEvent) => void): void;
  skipWaiting(): Promise<void>;
  readonly clients: { claim(): Promise<void> };
  readonly registration: { readonly scope: string };
}

const scope = self as unknown as ServiceWorkerScope;

const CACHE = "cs-study";

scope.addEventListener("install", (event) => {
  const store = async (): Promise<void> => {
    const cache = await caches.open(CACHE);
    await cache.addAll(SITE_FILES.map((file) => new URL(file, scope.registration.scope).href));
    await scope.skipWaiting();
  };
  event.waitUntil(store());
});

scope.addEventListener("activate", (event) => event.waitUntil(scope.clients.claim()));

scope.addEventListener("fetch", (event) => {
  const { request } = event;
  const isFile = SITE_FILES.some((file) => new URL(file, scope.registration.scope).href === withoutParameters(request.url));
  if (request.method === "GET" && isFile) {
    event.respondWith(load(request));
  } else if (request.mode === "navigate" && isSection(request.url)) {
    event.respondWith(fetch(request).catch(sectionPage));
  }
});

/** Whether this is the address of a section or of a topic, such as <site>/vector/push/. */
function isSection(url: string): boolean {
  const { scope: top } = scope.registration;
  return url.startsWith(top) && /^[a-z0-9_]+(\/[a-z0-9_]+)?\/?$/.test(withoutParameters(url).slice(top.length));
}

/** The page of any section, for when the server cannot be reached. They differ only in their <head>. */
async function sectionPage(): Promise<Response> {
  const cache = await caches.open(CACHE);
  const start = await cache.match(scope.registration.scope);
  if (start === undefined) {
    return Response.error();
  }
  const page = (await start.text()).replace('<base href="./" />', '<base href="' + scope.registration.scope + '" />');
  return new Response(page, { headers: { "Content-Type": "text/html; charset=utf-8" } });
}

async function load(request: Request): Promise<Response> {
  const cache = await caches.open(CACHE);
  const key = withoutParameters(request.url);
  let response: Response;
  try {
    response = await fetch(request);
  } catch (error) {
    const copy = await cache.match(key);
    if (copy === undefined) {
      throw error;
    }
    return copy;
  }
  if (response.status === 200) {
    await cache.put(key, response.clone());
  }
  return response;
}

function withoutParameters(url: string): string {
  return url.replace(/[?#].*$/, "");
}
