import { defineStore } from "pinia";
import { ElMessage } from "element-plus";

export const useToastStore = defineStore("toast", () => {
  function addToast(message, type = "info", duration = 3000) {
    ElMessage({
      message,
      type,
      duration,
      showClose: true,
    });
  }

  function success(message, duration) {
    addToast(message, "success", duration);
  }

  function error(message, duration) {
    addToast(message, "error", duration);
  }

  function warning(message, duration) {
    addToast(message, "warning", duration);
  }

  function info(message, duration) {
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
