import { StrictMode, useRef, useEffect } from "react";
import { createRoot } from "react-dom/client";
import init, { process_inputs, MovementDirections, ProjectileDirections, serialise_inp, update_state_serv } from "./simulation_pkg/simulation.js"

await init();



function Main() {
    const movementDir = useRef(MovementDirections.Right);
    const projectileDir = useRef(ProjectileDirections.Forwards);
    const socket = useRef(new WebSocket("ws://127.0.0.1:8080"));
    const serverResp = useRef(null);
    const TICKRATE = 10;
    useEffect(() => {
        socket.current.addEventListener("message", (e) => {
            console.log(`Server sent : ${e.data}`);
            serverResp.current = e.data;
        });
    
        socket.current.addEventListener("close", (e) => {
            console.log("CLOSED THE CONNECTION");
        });
    
        socket.current.addEventListener("open", (e) => {
            console.log(`Server connected : ${e}`);
            socket.current.send(serialise_inp(movementDir.current, projectileDir.current));
        });
        return (() => socket.current.close());
    }, [])


    useEffect(() => {
        function handleKeyUp(e) {
            switch (e.key) {
                case (" ") :
                    projectileDir.current = (projectileDir.current == ProjectileDirections.Backwards ? ProjectileDirections.Forwards : ProjectileDirections.Backwards);
                    break;
            };
        }
        addEventListener("keyup", handleKeyUp);
        return () => removeEventListener("keyup", handleKeyUp);
    })


    useEffect(() => {
        function handleKeyDown(e) {
            switch (e.key) {
                case ("w") :
                case ("W") :
                case ("ArrowUp") :
                    movementDir.current = MovementDirections.Up;                    
                    break;
                case ("ArrowDown") :
                case ("s") : 
                case ("S") :
                    movementDir.current = MovementDirections.Down;
                    break;
                case ("a") :
                case ("A") :
                case ("ArrowLeft") :
                    movementDir.current = MovementDirections.Left;
                    break;
                case ("d") :
                case ("D") : 
                case ("ArrowRight") : 
                movementDir.current = MovementDirections.Right;
                break;
            };
        } 
        addEventListener("keydown", handleKeyDown);   
        return () => removeEventListener("keydown", handleKeyDown);
    })

    async function tick_update() {
        console.log("CALLED");
        socket.current.send(serialise_inp(movementDir.current, projectileDir.current));
        update_state_serv(serverResp.current); // Note this doesn't wait for the latest server response.
        process_inputs(movementDir.current, projectileDir.current);
    }

    useEffect( () => {
        const id = setInterval(() => tick_update(), 1000 / TICKRATE);
        return () => clearInterval(id);
    })

    return (
        <>
            <canvas id="canvas" height="500" width="500"></canvas>
        </>
    )
}
console.log(document.getElementById("root"));
const root = createRoot(document.getElementById("root"));
root.render(
    <Main/>
)