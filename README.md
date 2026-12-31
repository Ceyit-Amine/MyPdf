<p align="center"><img src="src/assets/mypdf/MyPdf.png" alt="MyPdf glass M" width="88"></p>

# MyPdf

**A Windows PDF reader for long documents and late nights.** Open a PDF, resize the window, and keep reading. The page fits the available width, with a narrow margin and a soft shadow. Editing tools stay out of the way until you need them.

![MyPdf Home in light mode with a drop area, favorites and recent files](screenshots/home-light.jpg)

## Reading

Drop a PDF onto the window or press **Ctrl+O**. Open another document with the plus button, then move between tabs without leaving the reader. The Home button returns to the library while your documents stay open.

| Feature | How it works |
| --- | --- |
| Fit to width | Pages resize with the window. Scroll with the wheel, touchpad or Page Down without a visible scrollbar in Read mode. |
| Continuous reading | MyPdf prepares up to four pages ahead and reuses the parsed PDF. At higher zoom levels it requests fewer pages to limit memory use. |
| Night reading | Dark mode gives the page a charcoal background and soft light text. Scans and pictures change on screen too. Switch to Light for original colors. |
| Find | Press **Ctrl+F** to search the current PDF. |
| Favorites | Star a recent file to keep it in the sidebar. |
| Appearance | The Windows title bar, tabs, search fields and document area follow the selected theme. |

![A sample field guide in a narrow window with Find open](screenshots/reader.jpg)

The night palette applies only to the display. Saving and printing preserve the document colors. Explicit Reading Colors preferences take priority.

## Tools and commands

Choose **Tools** to organize pages, add comments, work with forms or combine files. Pin frequently used tools for quicker access. The grid rearranges itself as the window narrows.

![Recommended tools and pinning in the dark tool catalog](screenshots/tools.jpg)

<details>
<summary>Compact layout and command search</summary>

### Small windows

![Light mode with a compact three-column tools grid](screenshots/compact.jpg)

### Quick search

Press **Ctrl+K** and type a command. Try **Light gray** or **Dark gray** to switch the interface and page colors.

![Searching for a theme command in MyPdf](screenshots/search.jpg)

</details>

## Build on Windows

Use PowerShell 7, Git, stable Rust for the MSVC target, Visual Studio 2022 C++ Build Tools and a Windows SDK. Run the commands from a Developer PowerShell with the compiler and resource tools available. The first build needs an internet connection for the pinned source and Cargo dependencies.

```powershell
git clone https://github.com/Ceyit-Amine/MyPdf.git
cd MyPdf
.\Prepare.ps1
.\work\Build-MyPdf.ps1
.\work\dist\MyPdf\MyPdf.exe
```

The script builds a local executable. Optional OCR models and extra font packs are separate. The Windows installer definition is in [MyPdf.wxs](src/packaging/windows/MyPdf.wxs).

## Source layout

This repository contains the MyPdf customization files and a patch against [PdfCraft at 04ca55b](https://github.com/storytold/pdfcraft/tree/04ca55ba5130260adc25934746d8f6a14d93fc09). [Prepare.ps1](Prepare.ps1) fetches that revision into an ignored `work/` directory, checks and applies the patch, and copies the MyPdf files over it. It stops if the directory already exists so local edits are preserved.

- [Home and tool catalog](src/crates/ui-egui/src/home.rs) contains the sidebar, favorites, recent files and responsive tool cards.
- [MyPdf changes](mypdf.patch) covers the reader, theme, night rendering, window controls and desktop integration.
- [Brand assets](src/assets/mypdf) contains the glass M artwork and multi-size Windows icon.

Make changes to the matching files in `src/` or update the patch before committing. Changes made only inside `work/` are local.

## Credits and licensing

MyPdf is an independent customization of [PdfCraft](https://github.com/storytold/pdfcraft) by the ArtCraft Team and PdfCraft contributors. The project retains the upstream copyright and license notices. See [MIT](LICENSE-MIT), [Apache 2.0](LICENSE-APACHE) and [NOTICE](NOTICE). Third-party assets remain subject to their own licenses.

