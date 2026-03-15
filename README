**项目现状与驱动开发指南**

1. **内核启动配置**：
   目前 xv6 配置为自动测试模式，系统启动后将立即执行 `usertests`。测试成功则正常退出，若失败则系统挂起。如需进入 Shell 终端，请修改 `user/init.c` 第 48 行，将 `exec_usertests()` 替换为 `exec_sh()`。

2. **驱动架构概览**：
   内核包含两个核心驱动：**UART** 与 **Virtio_disk**。

   *   **复杂度评估**：在代码量、实现难度及依赖关系上，UART 相对简单，Virtio_disk 复杂度较高。
   *   **代码分布**：
       *   **C 实现**：分别位于 `kernel/uart_c.c` 和 `kernel/virtio_disk_c.c`。
       *   **Rust 实现**：统一存放于 `rlib/src/` 目录下。目前该目录已包含 UART 的 Rust 成功接入内核的代码，作为参考实现。
       *   **接口转换层**：`kernel/uart.c` 和 `kernel/virtio_disk.c` 作为“胶水代码”，负责衔接 C/Rust 接口与内核调用。

3. **命名规范与开发流程**：
   为了便于区分实现方案并在接口层快速切换，请遵循以下命名约定：

   *   **Rust 接口**：`r_<driver_name>_xxx`（如 `r_uart_init`）。
   *   **C 接口**：`c_<driver_name>_xxx`（如 `c_uart_init`）。

   **开发工作流**：在 `rlib/src` 中编写 Rust 驱动代码，随后在对应的接口转换层文件中进行函数替换与测试。

总而言之，在进行rust驱动开发时，只需要把rust驱动代码放在 `rlib/src` 目录下，并在`kernel/uart.c` 和 `kernel/virtio_disk.c`接口转换层进行相应的替换即可。

给模型的c驱动源代码：kernel/uart_c.c, kernel/virtio_disk_c.c + 其某些头文件

在当前文件夹执行`make qemu`命令启动内核。

执行`make qemu-log`可以将信息同步输出到log/xv6_output.log文件，方便模型读取。

执行`make qemu-trace`可以将信息同步输出到log/xv6_test_<time>.log文件，方便事后调试。