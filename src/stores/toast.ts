import { defineStore } from "pinia";
import { ElMessage } from "element-plus";

export const useToastStore = defineStore("toast", () => {
  function addToast(
    message: string,
    type: "success" | "warning" | "info" | "error" = "info",
    duration: number = 3000,
  ) {
    ElMessage({
      message,
      type,
      duration,
      showClose: true,
    });
  }

  function success(message: string, duration?: number) {
    addToast(message, "success", duration);
  }

  function error(message: string, duration?: number) {
    addToast(message, "error", duration);
  }

  function warning(message: string, duration?: number) {
    addToast(message, "warning", duration);
  }

  function info(message: string, duration?: number) {
    addToast(message, "info", duration);
  }

  return {
    addToast,
    success,
    error,
    warning,
    info,
  };
});
