# SiRuan Open License 1.0 (Desktop Client Edition)

`SPDX-License-Identifier: LicenseRef-SiRuan-Open-1.0`

**Version** 1.0 ｜ **Effective** 2026-11-30 ｜ **Copyright holder** Guangdong SiRuan Information Technology Co., Ltd.
**Subject** OA Desktop Client (oa-desktop, Tauri 2 shell)
**Source repository** https://gitcode.com/chen-weihua/oa-desktop

> **In one sentence**: you may use, modify, distribute and commercially exploit this software freely, on one condition — keep the "Technical Support" item in the top-left "Home" dropdown of the desktop client, together with its dialog. Comply, and you may use it as you like; do not comply, and you have no license.

## Preamble

This is a source-code license that permits free use, modification, distribution and commercial exploitation.

It has exactly one condition: keep the "Technical Support" item in the top-left "Home" dropdown of this software, and the "Technical Support" dialog window it opens.

If you comply, then as regards using, copying, modifying, merging, publishing, distributing, sublicensing and commercially exploiting the Software, no fee, no registration and no prior written permission are required.

To be clear: removing this UI mark is not one of those acts and is not granted free of charge under this Agreement. If removal is genuinely needed, a separate written authorisation must be obtained and a licence fee paid under Article 2.6.

If you do not comply, you hold no license to this software at all.

## License Basis (Explanatory)

The scope of the grant — use, copy, modify, merge, publish, distribute, sublicense and commercial exploitation, together with the "AS IS, without warranty" disclaimer — is modelled on the MIT License, with one additional condition: retention of the UI mark (Article 2). This Agreement may therefore be summarised as **"MIT grant scope + UI mark retention condition"**, and shares the same SPDX identifier and clause structure with this organisation's other repositories (oa-web, oa-service, oa-electron, appfa); only the location of the mark differs by product.

Note, however, that this Agreement as a whole is **not** the MIT License. Its SPDX identifier is `LicenseRef-SiRuan-Open-1.0`; it must not be labelled MIT, MIT License, or any OSI-approved license. The additional condition is an integral part of this Agreement.

Upstream components included in the Software (Tauri, WebView2, the Rust crate ecosystem) remain licensed under their original terms; see Appendix A and each component's own license.

## Article 1 — Definitions

1.1 **Software** means all source code, build artifacts, installers, assets, documentation and subsequent versions in this repository (oa-desktop).

1.2 **Technical Support Entry** means the "Technical Support" item in the dropdown to the right of the "Home" button at the top-left of the main window toolbar, placed between "Refresh" and "Clear All Cache", labelled "技术支持".

1.3 **Technical Support Window** means the local window opened by that entry (`ui/support.html`), containing the source repository address, the copyright and licensing statement, links to the license files, and the contact e-mail.

1.4 **Brand Marks** means the Entry and the Window together, including the label, icon, menu position, click behaviour, and all text, links and contact details inside the Window.

1.5 **You** means the natural person, legal entity or other organisation exercising the rights granted by this Agreement.

## Article 2 — Retention of the Brand Marks (the sole condition)

2.1 Every running interface of the Software must retain the Entry (1.2) and the Window (1.3). Their text, position, click behaviour and window content must not be deleted, hidden, obscured, emptied or altered.

2.2 Position and form:

- **(a) Position**: top-left of the main window toolbar, inside the dropdown to the right of the "Home" button, immediately after "Refresh" and before "Clear All Cache";
- **(b) Visibility**: when the dropdown opens, the Entry must be fully visible and clickable; it must not become invisible or unclickable due to menu height, scrolling, styling, scaling, full screen or tray mode;
- **(c) Click behaviour**: clicking must open the bundled local "Technical Support" window; it must not be turned into a no-op, a redirect to an unrelated page, or other content;
- **(d) Window content**: at minimum the repository `https://gitcode.com/chen-weihua/oa-desktop`; the copyright holder "Guangdong SiRuan Information Technology Co., Ltd."; the license name "SiRuan Open License 1.0" and its SPDX identifier; the contact e-mail `czyweihua@vip.qq.com`; and the statement that removal requires written authorisation.

2.3 The following constitute failure to retain the Brand Marks:

- (a) deleting or commenting out the "Technical Support" item in `ui/navmenu.html`, or removing the `support` branch in `nav_menu_action` and the window-opening implementation;
- (b) disabling the Entry or Window through styling (`display:none`, `visibility:hidden`, `opacity:0`, zero size, negative margins, same-colour text) or by excluding `navmenu.html` / `support.html` in build scripts or packaging configuration;
- (c) making the Entry invisible: shrinking the menu height, removing scrolling, covering it with another menu, or making it keyboard-only;
- (d) changing the click behaviour: no response, redirect to an unrelated page, opening other content in an external browser, or replacing "技术支持" with "Help", "Contact us", "Customer service" etc.;
- (e) altering the Window content: replacing, deleting, adding or rewriting any text, link or contact detail; substituting the repository address or license name; relabelling the license as MIT;
- (f) removing the Entry or Window after decompilation or repackaging, or substituting a self-built window of the same name.

2.4 If a distribution you obtained shows no such Entry, or the Entry is missing, the click opens nothing, or the Window content has been altered, the distributor has not granted you a license under this Agreement; obtain a compliant version from the official repository. Continued use of a non-compliant version is not authorised use.

2.5 The published official version governs the mark's content. Adjusting only colours, font sizes, icon stroke width, spacing or corner radius, without changing text or links, is not a modification; deleting or altering text, substituting links, hiding fields, or adding statements inconsistent with the official version is a modification.

### 2.6 Removal Authorisation for the Brand Marks (separate authorisation)【Important: paid authorisation】

- **(a)** The Brand Marks described in 2.1 **may be removed**, but only with the prior written authorisation of the copyright holder;
- **(b)** With authorisation, the licensee may remove, hide or rewrite the Entry and Window within the authorised scope, and Article 2 no longer applies to them;
- **(c)** The authorisation letter shall state: the authorised entity, the software version, the scope of the marks (entry / window), the term, the purpose and the consideration;
- **(d)** Without written authorisation, Article 2 continues to apply; breach is handled under Article 4.

**Fee schedule (Desktop Client Edition)** — charged per authorised entity, per year:

| Taxpayer category | Standard price |
| --- | --- |
| General taxpayer | RMB 800 |
| Small-scale taxpayer | RMB 500 |

"One authorised entity" means one independent legal person or other organisation; branches of the same entity are treated as one entity, while its parent, subsidiaries, sister companies and other affiliated legal persons are charged separately. The taxpayer category is determined by the entity's valid tax registration status at signing. A term of two years or more may enjoy a discount; quotation and settlement are governed by the signed authorisation letter. Enquiries: czyweihua@vip.qq.com.

## Article 3 — Grant

Subject to continued compliance with Article 2, the copyright holder grants you a worldwide, royalty-free, non-exclusive, sublicensable copyright license to:

3.1 use, copy, modify, merge, publish and distribute the Software;

3.2 use the Software for any purpose, including commercial use, internal operation and delivery to third parties;

3.3 redistribute modified versions under any license, including a proprietary license, without any obligation to disclose your modifications;

3.4 exercise the above rights without payment, registration or prior written permission. This paragraph applies only to 3.1 to 3.3 and does not cover the removal under Article 2.6;

3.5 where removal authorisation has been obtained under Article 2.6, the remaining rights under Article 3 are unaffected.

## Article 4 — Exclusion of License

**4.1 【Consequence of breach】** Failure to comply with Article 2, or removal, hiding or alteration of the Brand Marks without written authorisation under Article 2.6, automatically terminates all rights granted by this Agreement from the date of non-compliance; any subsequent use of the Software by you is unauthorised use.

4.2 All rights not expressly granted are reserved by the copyright holder.

## Article 5 — Third-party components

Third-party components, drivers, fonts and data resources included in the Software are licensed under their own terms and are not governed by this Agreement. In case of conflict, the third-party license prevails.

## Article 6 — Disclaimer

The Software is provided "AS IS", without warranty of any kind, express or implied, including but not limited to the warranties of merchantability, fitness for a particular purpose and non-infringement. In no event shall the copyright holder be liable for any claim, damage or other liability arising from the Software or its use.

## Article 7 — Termination and reinstatement

7.1 If you breach Article 2, this Agreement terminates automatically.

7.2 If, within 30 days of notice from the copyright holder, you restore the Brand Marks required by Article 2 and cease all non-compliant use, this Agreement is reinstated from the date of restoration.

7.3 Termination does not affect the copyright holder's right to claim for infringements occurring before termination.

## Article 8 — Miscellaneous

8.1 This Agreement is governed by the laws of the People's Republic of China.

8.2 Disputes are subject to the jurisdiction of the competent people's court at the copyright holder's domicile.

8.3 If any provision is held invalid, the remaining provisions remain in force.

8.4 The Chinese version prevails; this English version is for reference only.

---

## Notes

1. One condition only: keep the "Technical Support" entry in the top-left Home dropdown and its window (Article 2).
2. Do not delete or comment out that item, do not remove the window-opening code, do not hide it with styling, and do not exclude `navmenu.html` / `support.html` when packaging (Article 2.3(a)(b)).
3. Do not rename "技术支持", and do not make the click a no-op or a redirect (Article 2.3(c)(d)).
4. Do not alter the text, links or contact details in the Window; visual-only adjustments are not modifications (Article 2.5).
5. Removal requires prior written authorisation and a licence fee (Article 2.6): RMB 800/year per entity for general taxpayers, RMB 500/year per entity for small-scale taxpayers.
6. Removing the marks without authorisation terminates all rights; such use is unauthorised and may be pursued for infringement (Article 4.1).
7. Upstream open-source components remain under their original licenses (Article 5, Appendix A).

---

## Appendix A — Upstream components (summary)

| Component | License |
| --- | --- |
| Tauri 2 / tauri-build / tauri-plugin-* | MIT or Apache-2.0 |
| Rust standard library and crates | As declared in each crate's `Cargo.toml` |
| Microsoft Edge WebView2 Runtime | Microsoft license (distributed with the OS) |
| OA frontend and backend services | See the `LICENSE` of the respective repository |

The complete list is governed by `src-tauri/Cargo.lock` and each dependency's own license text.

---

Copyright holder: Guangdong SiRuan Information Technology Co., Ltd.
Source repository: https://gitcode.com/chen-weihua/oa-desktop
Contact: czyweihua@vip.qq.com
