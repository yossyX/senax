import { apiUrl } from "@/lib/api";
import * as React from "react";
import { useNavigate, useParams, useRevalidator, useRouteLoaderData } from "react-router";
import { Helmet } from "react-helmet-async";
import { Link } from "react-router";
import Container from "@cloudscape-design/components/container";
import { ContentLayout, Header } from "@cloudscape-design/components";
import Table from "@cloudscape-design/components/table";
import Box from "@cloudscape-design/components/box";
import SpaceBetween from "@cloudscape-design/components/space-between";
import Button from "@cloudscape-design/components/button";

function Models() {
  const navigate = useNavigate();
  const params = useParams();
  const group = params.group;
  const [ini_models] = useRouteLoaderData("api_models") as any;
  const [models, setModels] = React.useState(ini_models);
  // loader が再実行されたら一覧を同期する
  const [prevIniModels, setPrevIniModels] = React.useState(ini_models);
  if (ini_models !== prevIniModels) {
    setPrevIniModels(ini_models);
    setModels(ini_models);
  }
  const revalidator = useRevalidator();
  const [selectedItems, setSelectedItems] = React.useState([] as any);
  const handleClean = async () => {
    const msg =
      "Are you sure you want to delete the definitions you no longer need and re-sort them?";
    if (!confirm(msg)) {
      return;
    }
    const res = await fetch(
      apiUrl`/api/clean_api_server/${params.server}/${params.db}/${params.group}`,
    );
    if (!res.ok) {
      const response = await res.text();
      alert(response);
      return;
    }
    setModels(await res.json());
    revalidator.revalidate();
  };
  const handleDelete = async () => {
    const msg =
      selectedItems.length == 1
        ? `Are you sure you want to delete ${selectedItems[0].name}?`
        : "Are you sure you want to delete items?";
    if (!confirm(msg)) {
      return;
    }
    try {
      for (const item of selectedItems) {
        const res = await fetch(
          apiUrl`/api/api_server/${params.server}/${params.db}/${params.group}/${item.name}`,
          {
            method: "DELETE",
          },
        );
        if (!res.ok) {
          const response = await res.text();
          alert(response);
          return;
        }
        setModels((prev: any[]) => prev.filter((v: any) => v.name !== item.name));
      }
    } finally {
      setSelectedItems([]);
      revalidator.revalidate();
    }
  };

  return (
    <>
      <Helmet>
        <title>Senax Api Server ({group})</title>
      </Helmet>
      <ContentLayout header={<Header variant="h1">{group}</Header>}>
        <Container
          header={
            <Header
              variant="h2"
              actions={
                <SpaceBetween
                  direction="horizontal"
                  size="xs"
                  alignItems="center"
                >
                  <Button onClick={() => handleClean()}>Clean</Button>
                  <Button
                    onClick={() => handleDelete()}
                    disabled={selectedItems.length == 0}
                  >
                    Delete
                  </Button>
                  <Button variant="primary" onClick={() => navigate(`_create`)}>
                    Create
                  </Button>
                </SpaceBetween>
              }
            >
              Models
            </Header>
          }
        >
          <Table
            columnDefinitions={[
              {
                id: "name",
                header: "name",
                cell: (item: any) => <Link to={encodeURIComponent(item.name)}>{item.name}</Link>,
                isRowHeader: true,
              },
            ]}
            items={models}
            sortingDisabled
            onSelectionChange={({ detail }) =>
              setSelectedItems(detail.selectedItems)
            }
            selectedItems={selectedItems}
            selectionType="multi"
            variant="embedded"
            empty={
              <Box
                margin={{ vertical: "xs" }}
                textAlign="center"
                color="inherit"
              >
                <SpaceBetween size="m">
                  <b>No resources</b>
                </SpaceBetween>
              </Box>
            }
          />
        </Container>
      </ContentLayout>
    </>
  );
}
export default Models;
