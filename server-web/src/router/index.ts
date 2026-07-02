import {
  createRouter,
  createWebHashHistory,
  type RouteRecordRaw,
} from "vue-router";

const routes: RouteRecordRaw[] = [
  { path: "/", redirect: "/dashboard" },
  {
    path: "/dashboard",
    name: "Dashboard",
    component: () => import("../views/DashboardView.vue"),
  },
  {
    path: "/apps",
    name: "Apps",
    component: () => import("../views/AppsView.vue"),
  },
  {
    path: "/categories",
    name: "Categories",
    component: () => import("../views/CategoriesView.vue"),
  },
  {
    path: "/download-types",
    name: "DownloadTypes",
    component: () => import("../views/DownloadTypesView.vue"),
  },
  {
    path: "/logs",
    name: "Logs",
    component: () => import("../views/LogsView.vue"),
  },
  {
    path: "/settings",
    name: "Settings",
    component: () => import("../views/SettingsView.vue"),
  },
  { path: "/:pathMatch(.*)*", redirect: "/dashboard" },
];

const router = createRouter({
  history: createWebHashHistory(),
  routes,
});

export default router;
