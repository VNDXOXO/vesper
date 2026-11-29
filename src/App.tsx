import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

function App() {
  return (
    <main className="flex flex-col items-center justify-center">
      <div className="">
        <h1 className="text-4xl">Vesper</h1>
      </div>
      
      <div>
        <h2>Settings are coming in phase 2</h2>
      </div>
    </main>
  );
}

export default App;
