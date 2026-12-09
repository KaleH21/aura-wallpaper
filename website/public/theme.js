;(() => {
  try {
    const theme = localStorage.getItem('aura-theme')
    if (theme === 'dark' || theme === 'light')
      document.documentElement.dataset.theme = theme
  } catch {
    // The CSS system theme still applies when storage is unavailable.
  }
})()
