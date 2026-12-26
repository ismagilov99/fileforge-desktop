/* Автообновление намеренно выключено в этом профиле сборки. */
(function () {
"use strict";
window.ffUpdater = Object.freeze({
enabled: false,
reason: "Updater отключён до проверки официального API, подписей и rollback."
});
var original = window.openSettings;
if (typeof original !== "function") return;
window.openSettings = function () {
original();
var panel = document.getElementById("shB");
if (!panel || panel.querySelector("#ffUpdStatus")) return;
var status = document.createElement("p");
status.id = "ffUpdStatus";
status.style.cssText = "margin-top:10px;font-size:12px;color:var(--mu);line-height:1.5";
status.textContent = "Автоматические обновления отключены. Используйте только проверенные релизы и сверяйте SHA-256.";
panel.appendChild(status);
};
})();