import { createRouter, createWebHistory } from 'vue-router'
import HomeView from '../views/HomeView.vue'
import ConfigView from '../views/ConfigView.vue'
import BrowseView from '../views/BrowseView.vue'
import BucketsView from '../views/BucketsView.vue'

const routes = [
  {
    path: '/',
    name: 'home',
    component: HomeView
  },
  {
    path: '/buckets',
    name: 'buckets',
    component: BucketsView
  },
  {
    path: '/browse',
    redirect: '/browse/default'
  },
  {
    path: '/browse/:bucket/:path(.*)*',
    name: 'browse',
    component: BrowseView
  },
  {
    path: '/config',
    name: 'config',
    component: ConfigView
  }
]

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes
})

export default router
