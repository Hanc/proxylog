// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ProxyLog contributors

import { StrictMode } from "react"
import { createRoot } from "react-dom/client"
import { App } from "@/app/App"
import { lang, text } from "@/i18n"
import { setLanguage, setWindowTitle } from "@/lib/backend"
import "./index.css"

const root = document.getElementById("root")
if (!root) throw new Error("index.html has no #root element")

createRoot(root).render(
  <StrictMode>
    <App />
  </StrictMode>,
)

document.documentElement.lang = lang === "en" ? "en" : "zh-CN"
document.title = text.appName
void setWindowTitle(text.appName)
setLanguage(lang === "en").catch(() => {
  // Outside the app window there is no Rust side to tell.
})
