# MyPdf

Open **MyPdf.exe** and drop a PDF into its window. You can also press **Ctrl+O** to choose a file.

Pages fit the window width when opened and when the window changes width. Scroll to read and use **Ctrl+F** to search the document. Use the Home breadcrumb to visit your library and select a document tab to return to it.

Dark mode uses charcoal paper and soft light text for reading. It changes the on-screen appearance of images and scans as well. Choose Light mode to see the original colors. Explicit Reading Colors settings take priority. Printing and saving preserve the document colors.

Star a recent file to keep it in Favorites. Choose **Tools** to browse the tool catalog and pin frequently used tools. The sidebar and title bar adapt to the available space.

Windows uses the system title bar and OpenGL by default. If graphics initialization fails before the app starts, MyPdf retries with wgpu. You can explicitly select a backend for a single launch by setting the process environment variable `PDFCRAFT_RENDERER` to `gl` or `wgpu`.

MyPdf is a personal Windows build of PdfCraft. It has its own settings and recovery folders. Project promotions and online update checks have been removed. Links in documents retain the original confirmation prompt. Local builds do not update automatically.

## Source and build

The desktop entry point is in apps/pdfcraft. The reader and window controls are in crates/ui-egui. The supplied glass M icon is in assets/mypdf. The original project README describes upstream features, packaging and services.

To rebuild, run Build-MyPdf.ps1 from PowerShell with stable Rust for Windows MSVC, Visual Studio C++ tools and a Windows SDK installed. The development build goes into dist/MyPdf. The build retains the original Cargo package name for compatibility.
