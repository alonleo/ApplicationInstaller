import { defineStore } from "pinia";
import { ref, computed } from "vue";
import { invoke } from "@tauri-apps/api/core";

export interface Category {
  id: string;
  name: string;
  description: string | null;
  color: string | null;
  created_at: string;
  updated_at: string;
}

export const useCategoryStore = defineStore("category", () => {
  const categories = ref<Category[]>([]);
  const loading = ref(false);

  // Computed: map category name -> category object for quick lookup
  const categoryMap = computed(() => {
    const map: Record<string, Category> = {};
    for (const cat of categories.value) {
      map[cat.name] = cat;
    }
    return map;
  });

  // Get stored name for a category key
  function getCategoryName(categoryKey: string): string {
    if (!categoryKey) return "";
    const cat = categoryMap.value[categoryKey];
    return cat ? cat.name : categoryKey;
  }

  // Get description for a category
  function getCategoryDescription(categoryKey: string): string {
    if (!categoryKey) return "";
    const cat = categoryMap.value[categoryKey];
    return cat ? cat.description || "" : "";
  }

  // Get color for a category
  function getCategoryColor(categoryKey: string): string | null {
    if (!categoryKey) return null;
    const cat = categoryMap.value[categoryKey];
    return cat ? cat.color || null : null;
  }

  async function fetchCategories() {
    loading.value = true;
    try {
      categories.value = await invoke<Category[]>("get_categories");
    } catch (e) {
      // Fallback: hardcoded defaults when not in Tauri
      console.warn("Failed to fetch categories, using defaults:", e);
      categories.value = [
        {
          id: "browser",
          name: "browser",
          description: "Web browsing applications",
          color: "#409EFF",
          created_at: "",
          updated_at: "",
        },
        {
          id: "editor",
          name: "editor",
          description: "Code and text editors",
          color: "#67C23A",
          created_at: "",
          updated_at: "",
        },
        {
          id: "media",
          name: "media",
          description: "Media players and editors",
          color: "#909399",
          created_at: "",
          updated_at: "",
        },
        {
          id: "utility",
          name: "utility",
          description: "System utilities and tools",
          color: "#E6A23C",
          created_at: "",
          updated_at: "",
        },
        {
          id: "game",
          name: "game",
          description: "Games and entertainment",
          color: "#F56C6C",
          created_at: "",
          updated_at: "",
        },
        {
          id: "other",
          name: "other",
          description: "Other applications",
          color: "#909399",
          created_at: "",
          updated_at: "",
        },
      ];
    } finally {
      loading.value = false;
    }
  }

  async function addCategory(category: Category) {
    try {
      await invoke("add_category", { category });
      await fetchCategories();
    } catch (e) {
      console.error("Failed to add category:", e);
      throw e;
    }
  }

  async function updateCategory(category: Category) {
    try {
      await invoke("update_category", { category });
      await fetchCategories();
    } catch (e) {
      console.error("Failed to update category:", e);
      throw e;
    }
  }

  async function deleteCategory(id: string) {
    try {
      await invoke("delete_category", { id });
      await fetchCategories();
    } catch (e) {
      console.error("Failed to delete category:", e);
      throw e;
    }
  }

  return {
    categories,
    loading,
    categoryMap,
    getCategoryName,
    getCategoryDescription,
    getCategoryColor,
    fetchCategories,
    addCategory,
    updateCategory,
    deleteCategory,
  };
});
