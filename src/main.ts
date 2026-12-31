import { mount } from "svelte";
import App from "./App.svelte";
import "@fontsource-variable/geist";
import "./app.css";

export default mount(App, { target: document.getElementById("app")! });
