import {
  createRouter,
  createWebHashHistory,
  type RouteRecordRaw,
} from "vue-router";

const routes: RouteRecordRaw[] = [
  {
    path: "/",
    redirect: "/home",
  },
  {
    path: "/home",
    name: "Home",
    component: () => import("../views/HomeView.vue"),
  },
  {
    path: "/operations",
    name: "Operations",
    component: () => import("../views/OperationView.vue"),
  },
  {
    path: "/settings",
    name: "Settings",
    component: () => import("../views/SettingsView.vue"),
  },
  {
    path: "/logs",
    name: "Logs",
    component: () => import("../views/LogView.vue"),
  },
  {
    path: "/data-manage",
    name: "DataManage",
    component: () => import("../views/DataManageView.vue"),
  },
  { path: "/:pathMatch(.*)*", redirect: "/home" },
];

const router = createRouter({
  history: createWebHashHistory(),
  routes,
});

export default router;
