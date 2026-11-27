import { StrictMode, useRef, useEffect } from "react";
import { createRoot } from "react-dom/client";
import init, { tick, Player, MovementDirections, ProjectileDirections } from "./simulation_pkg/simulation.js"

await init();

function Main() {
    const canvaRef = useRef();
    const playerRef = useRef(new Player(50,50,10,0));
    playerRef.current.size = 70;

    async function updateCanvas() {
        const {height, width} = canvaRef.current;
        const ctx = canvaRef.current.getContext("2d");
        ctx.reset();
        ctx.strokeRect(0, 0, width, height);
        ctx.fillStyle = "blue";
        const {center_x, center_y, size,  t} = playerRef.current;
        ctx.roundRect(center_x - size / 2, center_y - size / 2, size, size, size / 2);
        ctx.fill();
    }

    useEffect(
        () => {
            const id = setInterval(() => {
                updateCanvas();
            }, 500);
            return () => clearInterval(id);
        }
    );

    async function testing() {
        tick(playerRef.current, MovementDirections.Right, ProjectileDirections.Forwards);
    }

    return (
        <>
            <canvas ref={canvaRef} height="500" width="500"></canvas>
            <button onClick={() => testing()}>CLICK</button>
        </>
    )
}
console.log(document.getElementById("root"));
const root = createRoot(document.getElementById("root"));
root.render(
    <StrictMode>
        <Main/>
    </StrictMode>
)