<template>
  <div class="flex items-center gap-4 rounded-md bg-[#16161d] px-5 py-4 text-white shadow-lg">
    <img v-if="avatarUrl" :src="avatarUrl" alt="" referrerpolicy="no-referrer" class="h-14 w-14 shrink-0 rounded-full object-cover" />
    <div class="min-w-0">
      <p class="text-xs font-bold tracking-widest text-[#fb7185] uppercase">New subscriber</p>
      <p class="truncate text-xl font-extrabold">{{ name }}</p>
      <p class="text-sm text-[#ffffffb3]">just subscribed!</p>
    </div>
  </div>
</template>
