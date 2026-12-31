<p align="center">
  <img src="src/assets/mypdf/MyPdf.png" width="84" alt="">
</p>
<h1 align="center">MyPdf</h1>
<p align="center"><strong>A Windows PDF reader with a quiet reading view and a separate workspace for editing.</strong></p>
<p align="center">
  <a href="https://github.com/Ceyit-Amine/MyPdf/releases/latest/download/MyPdf-Setup.msi"><img src="screenshots/download-windows.svg" width="294" alt="Download MyPdf for Windows x64 (MSI)"></a>
  <br>
  Windows x64 · <a href="https://github.com/Ceyit-Amine/MyPdf/releases/latest/download/MyPdf-Setup.msi">MyPdf-Setup.msi</a> · <a href="https://github.com/Ceyit-Amine/MyPdf/releases/latest">Release notes and checksum</a>
</p>
<p align="center">
  <a href="#reading">Reading</a> ·
  <a href="#pdf-tools">PDF tools</a> ·
  <a href="#shortcuts">Shortcuts</a> ·
  <a href="#build-on-windows">Build on Windows</a> ·
  <a href="#source-and-licenses">Source and licenses</a>
</p>

![MyPdf Home in light mode with a PDF drop area, recent files and a Favorites sidebar](screenshots/home-light.png)

## Install on Windows

1. [Download MyPdf-Setup.msi](https://github.com/Ceyit-Amine/MyPdf/releases/latest/download/MyPdf-Setup.msi) and open it to install MyPdf for your Windows account.
2. Launch **MyPdf** from the Start menu or desktop and drop a PDF into the window.

The installer is unsigned. Windows may show an unknown publisher warning. You can verify the file using the SHA-256 checksum in the [release notes](https://github.com/Ceyit-Amine/MyPdf/releases/latest).

[Code signing policy](SIGNING.md) · [Privacy](SIGNING.md#privacy)

To uninstall, open **Windows Settings → Apps → Installed apps**, select **MyPdf** and choose **Uninstall**.

## Reading

Open a second document in a tab, or return to **Home** without closing your files. Star a recent file to keep it in **Favorites**.

- **Fit to width.** Resize the window and the page follows. A narrow margin and a soft shadow separate each page from the background.
- **Continuous scrolling.** Use the mouse wheel, touchpad or Page Down. Read mode hides both scrollbars and prepares up to four pages ahead, depending on page size and zoom.
- **Night reading.** Press **Ctrl+K** and choose **Dark gray** for charcoal pages and soft text. The theme also covers the title bar, sidebar and tools.

![MyPdf Home in dark mode with a matching Windows title bar and sidebar](screenshots/home-dark.png)

> Dark mode also changes how photos and scans look on screen. Choose **Light gray** to check original colors. Saving and printing preserve the document colors. Custom **Reading Colors** settings take priority over the theme.

## PDF tools

Open **All Tools** from the sidebar or choose **Tools** above a document. Start with a recommended tool, or select **Pin a tool** to keep your frequently used actions together.

![All Tools with recommended actions and a section for pinned tools](screenshots/all-tools.png)

### Find the right tool

| Task | Where to start |
| --- | --- |
| Rotate or remove pages before sharing a file | **Review** → **Organize pages** |
| Highlight text or leave a sticky note | **Review** → **Add comments** |
| Merge several documents into one PDF | **Create & Edit** → **Combine files** |
| Add fields to a form or complete an existing one | **Forms & Sign** → **Prepare a form** or **Fill & Sign** |
| Recognize text in scanned pages | **Convert & Protect** → **Scan & OCR** |

![All six tool categories, including Production and Advanced, with their individual commands](screenshots/tool-categories.png)

## Shortcuts

| Keys | Action |
| --- | --- |
| <kbd>Ctrl</kbd> + <kbd>O</kbd> | Open a PDF |
| <kbd>Ctrl</kbd> + <kbd>F</kbd> | Find text in the current document |
| <kbd>Ctrl</kbd> + <kbd>K</kbd> | Search commands and themes |
| <kbd>Page Down</kbd> / <kbd>Page Up</kbd> | Move forward or back in the document |

## Build on Windows

Use **PowerShell 7**, Git, stable Rust with the MSVC toolchain, Visual Studio 2022 C++ Build Tools and a Windows SDK. Open a Developer PowerShell with the compiler and resource tools on your path. The first build downloads the pinned source revision and Cargo dependencies.

```powershell
git clone https://github.com/Ceyit-Amine/MyPdf.git
cd MyPdf
.\Prepare.ps1
.\work\Build-MyPdf.ps1
.\work\dist\MyPdf\MyPdf.exe
```

The [build script](Build-MyPdf.ps1) creates a local executable in `work\dist\MyPdf`. Local builds do not update automatically. OCR models and extra font packs are separate. For installer packaging, see the [WiX definition](src/packaging/windows/MyPdf.wxs).

## Source and licenses

MyPdf is an independent Windows customization of [PdfCraft](https://github.com/storytold/pdfcraft). This repository contains the MyPdf source files and integration patch. [Prepare.ps1](Prepare.ps1) fetches [upstream revision 04ca55b](https://github.com/storytold/pdfcraft/tree/04ca55ba5130260adc25934746d8f6a14d93fc09), checks and applies the patch, then copies the MyPdf files into `work/`.

| Project files | What they contain |
| --- | --- |
| [Home and tools](src/crates/ui-egui/src/home.rs) | Sidebar, favorites, recent files and tool cards |
| [Page preloading](src/crates/ui-egui/src/canvas/read_ahead.rs) | Page and memory limits for continuous reading |
| [Integration patch](mypdf.patch) | Reader layout, night rendering, window controls and desktop integration |
| [App artwork](src/assets/mypdf) | MyPdf logo and Windows icons |

The preparation script stops if `work/` already exists. Git ignores that directory, so copy your changes back to `src/` or update the patch before committing.

MyPdf retains the copyright and license notices of the ArtCraft Team and PdfCraft contributors. See the [MIT license](LICENSE-MIT), [Apache License 2.0](LICENSE-APACHE) and [NOTICE](NOTICE). Third-party assets retain their own licenses.
