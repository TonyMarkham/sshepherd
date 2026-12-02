# Administrator Console And Sole Agent Teardown

> [!PURPOSE]
>
> Closes the administrator console the setup had you open.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Close the administrator console

> [!WHY]
>
> The tests after this one run in your ordinary test console, not one with administrator rights.

> [!EXPECTED]
>
> The administrator console closes, and your ordinary test console is the one left open.
