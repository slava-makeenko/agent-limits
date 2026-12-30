import { render } from "solid-js/web";
import { connect } from "./api";
import { App } from "./App";
import "./styles/tokens.css";
import "./styles/base.css";
import "./styles/panel.css";
import "./styles/settings.css";

const root = document.getElementById("root")!;
connect()
  .then(({ backend, window: kind }) => {
    const report = (message: string) => void backend.reportError(message).catch(() => {});
    window.addEventListener("error", (event) => report(`${event.message} at ${event.filename}:${event.lineno}`));
    window.addEventListener("unhandledrejection", (event) => report(String(event.reason)));
    render(() => <App backend={backend} kind={kind} />, root);
  })
  .catch((error) => {
    root.textContent = String(error);
  });
