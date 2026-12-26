// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
(function () {
  const year = new Date().getFullYear();
  document.querySelectorAll("[data-year]").forEach((el) => {
    el.textContent = String(year);
  });

  const nav = document.querySelector(".nav");
  if (nav) {
    window.addEventListener("scroll", () => {
      nav.style.boxShadow = window.scrollY > 8 ? "0 8px 24px rgba(0,0,0,0.28)" : "none";
    });
  }
})();
