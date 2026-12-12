import React from "react";
import ReactDOM from "react-dom/client";
import { Toaster } from "sonner";
import { 应用壳 } from "./组件/应用壳";
import "./样式/globals.css";
import "./样式/App.css";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <应用壳 />
    <Toaster position="bottom-left" theme="dark" richColors />
  </React.StrictMode>,
);
