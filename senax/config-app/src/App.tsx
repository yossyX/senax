import { createBrowserRouter } from "react-router";
import { RouterProvider } from "react-router/dom";
import router from "./router";
// import { useState } from 'react'
import "./App.css";

function App() {
  const content = createBrowserRouter(router);
  return (
    <RouterProvider router={content} />
  );
}

export default App;
