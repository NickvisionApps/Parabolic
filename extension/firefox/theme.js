const darkTheme = window.matchMedia('(prefers-color-scheme: dark)');

function applyTheme() {
  document.documentElement.classList.toggle('dark', darkTheme.matches);
}

darkTheme.addEventListener('change', applyTheme);
applyTheme();
