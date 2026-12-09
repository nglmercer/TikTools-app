<template>
  <div class="animate-fade-in-up flex items-center gap-4 rounded-md border-l-4 border-[#22c55e] bg-[linear-gradient(135deg,#1f1f30,#12121a)] px-5 py-4 text-white shadow-lg">
    <img v-if="avatarUrl" :src="avatarUrl" alt="" referrerpolicy="no-referrer" class="h-14 w-14 shrink-0 rounded-full object-cover" />
    <div v-else class="flex h-14 w-14 shrink-0 items-center justify-center rounded-full bg-[#22c55e] text-xl font-extrabold text-[#101018]">{{ name[0] }}</div>
    <div class="min-w-0">
      <p :key="name" class="animate-fade-in truncate text-xl font-extrabold">{{ name }}</p>
      <p class="text-sm text-[#ffffffb3]">just followed!</p>
    </div>
  </div>
</template>
