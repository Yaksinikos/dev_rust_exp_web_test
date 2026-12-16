const slider = document.querySelector("#slide");
const track = document.querySelector(".track");
const toggle = document.querySelector("#autoplay");
const images = Array.from(track.children);
const slideIntervalMs = 4000;
let timer;

function selectSlide(index) {
    slider.value = index;
    track.style.transform = `translateX(-${index * 100}%)`;
    images.forEach((image, position) => {
        image.setAttribute("aria-hidden", String(position !== index));
    });
}

function advanceSlide() {
    selectSlide((slider.valueAsNumber + 1) % images.length);
}

function setPlaying(playing) {
    clearInterval(timer);
    timer = playing ? setInterval(advanceSlide, slideIntervalMs) : undefined;
    toggle.textContent = playing ? "Pause slideshow" : "Play slideshow";
}

slider.addEventListener("input", () => {
    setPlaying(false);
    selectSlide(slider.valueAsNumber);
});
toggle.addEventListener("click", () => setPlaying(timer === undefined));
selectSlide(0);
setPlaying(!matchMedia("(prefers-reduced-motion: reduce)").matches);
