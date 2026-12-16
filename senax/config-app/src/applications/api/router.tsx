/* eslint-disable react-refresh/only-export-components */
import { apiUrl } from "@/lib/api";
import { Suspense, lazy } from "react";
import { RouteObject, redirect } from "react-router";

import SuspenseLoader from "src/components/SuspenseLoader";

const Loader = (Component: any) => (props: any) => (
  <Suspense fallback={<SuspenseLoader />}>
    <Component {...props} />
  </Suspense>
);

const Config = Loader(lazy(() => import("./Config")));
const Db = Loader(lazy(() => import("./Db")));
const DbConfig = Loader(lazy(() => import("./DbConfig")));
const Groups = Loader(lazy(() => import("./Groups")));
const Models = Loader(lazy(() => import("./Models")));
const EditApi = Loader(lazy(() => import("./EditApi")));

async function fetch_json(url: string) {
  const res = await fetch(url);
  if (res.status === 200) {
    return res.json();
  }
  throw new Response("Not Found", { status: res.status });
}

const routes: RouteObject[] = [
  {
    path: ":server",
    id: "db_list",
    loader: async ({ params }) => {
      return fetch_json(apiUrl`/api/api_server/${params.server}/_db`);
    },
    handle: {
      crumb: (match: any) => ({ text: match.params.server, href: match.pathname })
    },
    children: [
      {
        path: "",
        element: <Db />,
      },
      {
        path: "_config",
        element: <Config />,
        loader: async ({ params }) => {
          return Promise.all([
            fetch_json(apiUrl`/api/api_config_schema`),
            fetch_json(apiUrl`/api/api_server/${params.server}/_config`),
          ]);
        },
        action: async ({ params, request }) => {
          const data = await request.json();
          const res = await fetch(apiUrl`/api/api_server/${params.server}/_config`, {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify(data),
          });
          if (res.ok) {
            return redirect(`..`);
          }
          const response = await res.text();
          return response;
        },
        handle: {
          crumb: () => ({ text: 'Config', href: "#" })
        },
      },
      {
        path: ":db",
        id: "api_groups",
        loader: async ({ params }) => {
          return fetch_json(
            apiUrl`/api/api_server/${params.server}/${params.db}/_config`,
          );
        },
        handle: {
          crumb: (match: any) => ({ text: match.params.db, href: match.pathname })
        },
        children: [
          {
            path: "",
            element: <Groups />,
          },
          {
            path: "_config",
            element: <DbConfig />,
            loader: async ({ params }) => {
              return Promise.all([
                fetch_json(apiUrl`/api/api_db_schema`),
                fetch_json(
                  apiUrl`/api/api_server/${params.server}/${params.db}/_config`,
                ),
                fetch_json(apiUrl`/api/api_server/${params.server}/_config`),
                fetch_json(apiUrl`/api/api_server/${params.server}/${params.db}/_groups`),
              ]);
            },
            action: async ({ params, request }) => {
              const data = await request.json();
              const res = await fetch(
                apiUrl`/api/api_server/${params.server}/${params.db}/_config`,
                {
                  method: "POST",
                  headers: { "Content-Type": "application/json" },
                  body: JSON.stringify(data),
                },
              );
              if (res.ok) {
                return redirect(`..`);
              }
              const response = await res.text();
              return response;
            },
            handle: {
              crumb: () => ({ text: 'Config', href: "#" })
            },
          },
          {
            path: ":group",
            id: "api_models",
            loader: async ({ params }) => {
              return Promise.all([
                fetch_json(
                  apiUrl`/api/api_server/${params.server}/${params.db}/${params.group}`,
                ),
                fetch_json(apiUrl`/api/api_schema`),
                fetch_json(apiUrl`/api/api_server/${params.server}/${params.db}/${params.group}/_models`),
                fetch_json(apiUrl`/api/api_server/${params.server}/_config`),
                fetch_json(apiUrl`/api/api_server/${params.server}/${params.db}/_config`),
              ]);
            },
            handle: {
              crumb: (match: any) => ({ text: match.params.group, href: match.pathname })
            },
            children: [
              {
                path: "",
                element: <Models />,
              },
              {
                path: "_create",
                element: <EditApi />,
                action: async ({ params, request }) => {
                  const data = await request.json();
                  const res = await fetch(
                    apiUrl`/api/api_server/${params.server}/${params.db}/${params.group}`,
                    {
                      method: "POST",
                      headers: { "Content-Type": "application/json" },
                      body: JSON.stringify(data),
                    },
                  );
                  if (res.ok) {
                    return redirect(`..`);
                  }
                  const response = await res.text();
                  return response;
                },
                handle: {
                  crumb: () => ({ text: 'New', href: "#" })
                },
              },
              {
                path: ":model",
                element: <EditApi />,
                action: async ({ params, request }) => {
                  const data = await request.json();
                  const res = await fetch(
                    apiUrl`/api/api_server/${params.server}/${params.db}/${params.group}/${params.model}`,
                    {
                      method: "PUT",
                      headers: { "Content-Type": "application/json" },
                      body: JSON.stringify(data),
                    },
                  );
                  if (res.ok) {
                    return redirect(`..`);
                  }
                  const response = await res.text();
                  return response;
                },
                handle: {
                  crumb: (match: any) => ({ text: match.params.model, href: match.pathname })
                },
              },
            ],
          },
        ],
      },
    ],
  },
];

export default routes;
