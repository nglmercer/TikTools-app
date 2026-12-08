<template>
  <div class="mb-2 flex items-start gap-3 rounded-md bg-[#16161ddb] px-4 py-3 text-white shadow-lg">
    <img v-if="avatarUrl" :src="avatarUrl" alt="" referrerpolicy="no-referrer" class="h-7 w-7 shrink-0 rounded-full object-cover" />
    <div class="min-w-0">
      <p class="truncate text-sm font-bold">{{ name }}</p>
      <p class="text-sm text-[#ffffffd9]">{{ message }}</p>
    </div>
  </div>
</template>
