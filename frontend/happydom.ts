// Feature 001 — bun test preload: install happy-dom's window/document globals so
// @testing-library/react can mount components in a DOM during `bun test`.
import { GlobalRegistrator } from "@happy-dom/global-registrator";

GlobalRegistrator.register();
