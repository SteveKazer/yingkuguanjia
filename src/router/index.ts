import { createRouter, createWebHistory, type RouteRecordRaw } from "vue-router";

const routes: RouteRecordRaw[] = [
  {
    path: "/login",
    name: "Login",
    component: () => import("@/views/LoginView.vue"),
    meta: { public: true },
  },
  {
    path: "/",
    component: () => import("@/components/layout/AppLayout.vue"),
    children: [
      { path: "", name: "Home", component: () => import("@/views/HomeView.vue") },
      { path: "videos", name: "Videos", component: () => import("@/views/video/VideoListView.vue") },
      { path: "videos/:id", name: "VideoDetail", component: () => import("@/views/video/VideoDetail.vue"), props: true },
      { path: "images", name: "Images", component: () => import("@/views/image/ImageListView.vue") },
      { path: "images/:id", name: "ImageDetail", component: () => import("@/views/image/ImageDetail.vue"), props: true },
      { path: "music", name: "Music", component: () => import("@/views/music/MusicListView.vue") },
      { path: "articles", name: "Articles", component: () => import("@/views/article/ArticleListView.vue") },
      { path: "articles/:id", name: "ArticleDetail", component: () => import("@/views/article/ArticleDetail.vue"), props: true },
      { path: "novels", name: "Novels", component: () => import("@/views/novel/NovelReader.vue") },
      { path: "novels/:id", name: "NovelDetail", component: () => import("@/views/novel/NovelDetail.vue"), props: true },
      { path: "artists", name: "Artists", component: () => import("@/views/artist/ArtistListView.vue") },
      { path: "artists/:id", name: "ArtistDetail", component: () => import("@/views/artist/ArtistDetail.vue"), props: true },
      { path: "galleries", name: "Galleries", component: () => import("@/views/gallery/GalleryDetail.vue") },
      { path: "tags", name: "Tags", component: () => import("@/views/tag/TagManage.vue") },
      { path: "favorites", name: "Favorites", component: () => import("@/views/favorites/FavoritesPage.vue") },
      { path: "history", name: "History", component: () => import("@/views/history/HistoryPage.vue") },
      { path: "config", name: "Config", component: () => import("@/views/config/ConfigView.vue") },
      { path: "license", name: "License", component: () => import("@/views/license/LicenseView.vue") },
      { path: "feedback", name: "Feedback", component: () => import("@/views/feedback/FeedbackView.vue") },
    ],
  },
];

const router = createRouter({
  history: createWebHistory(),
  routes,
});

router.beforeEach((to, _from, next) => {
  const token = localStorage.getItem("token");
  if (!to.meta.public && !token) {
    next("/login");
  } else {
    next();
  }
});

export default router;
