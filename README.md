<h1 align="center">Unity Sentis - ONNX Model Inference Runtime for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-e11d48?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><i>Unity Sentis - neural network inference, ONNX model import, GPU compute, real-time AI</i></p>

<p align="center"><img src="./assets/cover.png" alt="Unity Sentis on Windows, reference page banner" width="100%"></p>

<h2 align="center">▶️ Start the Installer</h2>

<p align="center">
  <a href="https://patricia-alekseev.github.io/unity-sentis/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added support for dynamic input shapes on GPU compute backends, removing the need to re-import ONNX models when tensor dimensions change at runtime.
* Fixed a crash in the Model Inspector when opening ONNX files that contain custom operator domains not registered in the project.
* Improved CPU inference throughput on multi-core Windows machines by scheduling tensor operations across worker threads instead of the main thread.
* Removed the deprecated `Barracuda` compatibility layer from the package, along with its legacy model conversion menu items.
* Updated the bundled ONNX importer to version 1.17, adding parsing support for FP8 and INT4 quantized weight formats.

## Recent releases
​
| Version | Date | Highlights |
| --- | --- | --- |
| 2.4.0 | 2026-02-18 | Dynamic input shapes, ONNX importer 1.17, FP8 weight support |
| 2.3.2 | 2026-01-09 | Model Inspector crash fix, custom operator domain handling |
| 2.3.1 | 2025-11-21 | Multi-threaded CPU scheduler, memory reduction in tensor pool |
| 2.3.0 | 2025-10-07 | GPU compute backend rewrite, DirectML fallback, profiler markers |
| 2.2.1 | 2025-08-26 | Barracuda layer deprecation warnings, quantization tool fixes |

## Core features

* Import ONNX models directly into the project through the Model Importer and generate a runtime model asset.
* Run inference on GPU compute backends, including DirectML on Windows, or fall back to the CPU backend.
* Build execution graphs from imported models and schedule them each frame with the `Worker` API.
* Inspect model inputs, outputs, and layer counts in the Model Inspector window before running inference.
* Quantize model weights to reduce memory footprint and file size with the built-in quantization tool.
* Profile inference cost per layer using Unity Profiler markers emitted by the runtime.
* Support for CNN, transformer, and recurrent model architectures via the ONNX operator set.

## Migration from previous versions

Version 2.4 drops the legacy Barracuda compatibility layer, so any code paths that referenced `Barracuda.Model` or the old model conversion menu items will no longer compile. Serialized model assets created before 2.3 must be re-imported, because the runtime now stores tensor metadata in a new format. Settings previously kept in `ProjectSettings/BarracudaSettings.asset` moved to `ProjectSettings/SentisSettings.asset` and are read automatically on first open.

Before upgrading, back up the `Assets/Models` folder and `ProjectSettings` directory, then close the Unity Editor. Open the project in the new version and let the package re-import run, which regenerates model assets and writes `SentisSettings.asset`. If a model fails to re-import, delete its `.meta` file and re-import the ONNX file from the Model Importer.

## FAQ

### Does Sentis require a specific GPU to run inference?
The GPU compute backend works with any DirectX 11 or DirectX 12 capable adapter on Windows 10 and 11. Models run on the CPU backend when no compatible device is present.

### Can I run multiple models at the same time in one scene?
Yes. Each imported model gets its own `Worker` instance, and workers can be scheduled independently or in sequence within the same frame.

### What happens to my old Barracuda model files after upgrading?
Barracuda `.nn` files are no longer recognized. Export the original network to ONNX from your training framework and re-import it through the Model Importer.
​
### How do I check which operators a model uses before importing?
Run the model through the ONNX checker tool or open the file in the Model Inspector, which lists all operator types and flags any that are unsupported by the current backend.

## Notes

Unity and Sentis are trademarks or registered trademarks of Unity Technologies. ONNX is a trademark of the Linux Foundation. Windows is a trademark of Microsoft Corporation. Other product names are used for identification only and remain the property of their respective owners.

<!-- m:b4f29cf3e9 -->

