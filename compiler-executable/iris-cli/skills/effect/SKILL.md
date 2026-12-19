---
name: effect
description: Builds and tests services with Iris.Effect in PureScript. Use when writing Eff actions or accessors, wiring resources with Assembly, handling callbacks or server shutdown in Eff, replacing services in tests, or fixing Has constraints and missing or duplicate services in Iris.Effect. Skip ordinary Effect code that does not use Iris.Effect.
---

# Services with Iris.Effect

Express dependencies with `Has` constraints. An accessor is a top-level function that reads one service under a `Has` constraint to perform an operation, such as `Catalogue.title`. Use `Eff.service` and `Eff.call` only inside accessors. Application code calls accessors, such as `Catalogue.title 42`, and combines their results. Use `Assembly` to acquire shared resources and start services in dependency order.

Iris includes `Iris.Effect`. To add the `iris-effect` library to a workspace, run `iris vendor iris-effect`, then `iris add -p <package> iris-effect`.

## Types

Most code imports these:

```purescript
import Iris.Effect (class Has, Environment, None, type (&))
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Environment as Environment
import Iris.Effect.Assembly (Assembly, (&))
import Iris.Effect.Assembly as Assembly
import Iris.Effect.Fiber (Exit(..))
```

- `Eff services error value` (`Iris.Effect.Eff`) is the effect type: an action that can use the services in `services`, may fail with `error`, and produces `value`. A running `Eff` action is a fiber.
- A service set has kind `Services` and is written with `&` from `Iris.Effect`: `Pool & Catalogue & Inventory`. A single type is a one-service set, `None` is the empty set, and a type variable such as `s` is an open set that may hold more services. In a set type, order and repetition do not change membership. Name a set with a synonym such as `type Clock = Time & Timer`.
- A service is a `newtype` or `data` type, and a set holds one service per type constructor. Two services built from one type, such as two caches or two connection pools, each get their own newtype.
- `Has A s` means the set `s` contains `A`; `Has (A & B) s` means it contains both.
- `Environment services` holds the service values for a set. Use `Environment.none` for no services, `Environment.singleton pool` for one, and `Environment.join pool cache` for two. Use `Environment.union` to combine two environments. When building an environment, supply each service only once.
- `Assembly input error output` builds an `Environment output` from an `Environment input` and may fail with `error`.
- The imports above use `&` in types for service sets and in expressions for groups of `Assembly.parallel` actions.

## Write a service

A service that depends on other services takes one of two forms. Choose by what a test replaces:

- When tests replace its dependencies and keep its behaviour, wrap their environment in a `newtype`, as with `Catalogue` below. A test of the real `Catalogue.title` supplies a stub `Replica` and a `Metrics`, then runs `Catalogue.live`.
- When tests or callers replace the service itself, wrap a record of functions in a `newtype`, as with `Payments` below. A test supplies a stub `Payments` and needs no `Http`.

For the first form, the constructor captures the environment with `Eff.capture`, and each accessor runs inside it with `Eff.within`:

```purescript
newtype Catalogue = Catalogue (Environment (Replica & Metrics))

derive instance Newtype Catalogue _

live :: forall s e. Has (Replica & Metrics) s => Eff s e Catalogue
live = Catalogue <$> Eff.capture

title :: forall s e. Has Catalogue s => Int -> Eff s e (Maybe String)
title bookId = Eff.within @Catalogue do
  Metrics.record "catalogue.lookups"
  Database.title bookId
```

- `Eff.capture` returns the environment of the services named in the result type, which must all be in the caller's set.
- `Eff.within @Catalogue action` reads `Catalogue` and runs `action` with its environment. It requires the wrapper's `Newtype` instance, so import `Data.Newtype (class Newtype)` and derive it. Callers of `title` need only `Has Catalogue`, not `Replica` or `Metrics`.
- Inside `within`, call other services through their own accessors: here `Database.title` uses `Replica` and `Metrics.record` uses `Metrics`. Both leave the error type open, so `title` does too; if either required `String`, `title` would return `Eff s String (Maybe String)`. If an accessor uses a service the environment does not hold, Iris reports `Service 'X' is not declared` there.
- Give constructors and accessors an open service set `s`, with a `Has` constraint for each service they need.

For the second form, each record function returns an `Eff None` action. The constructor captures any dependencies, and each function supplies them with `Eff.provide`. The `charge` accessor needs only `Has Payments s`:

```purescript
newtype Payments = Payments { charge :: Charge -> Eff None String Receipt }

http :: forall s e. Has Http s => String -> Eff s e Payments
http url = do
  services <- Eff.capture @Http
  pure $ Payments { charge: \request -> Eff.provide services (Http.post url request) }

charge :: forall s. Has Payments s => Charge -> Eff s String Receipt
charge request = Eff.call \(Payments { charge }) -> charge request
```

- `Eff.call` reads the service named by the function's pattern, applies the function to it, and runs the resulting `Eff None` action in the caller's set. Use `Eff.expand` when you already have an `Eff None` action.
- A test provides another implementation: `Assembly.provide (Payments { charge: \_ -> pure receipt })`.
- A service whose value is the useful part, such as a logger, a connection pool, or a job queue, gets accessors that read it with `Eff.service` and act on it: `record :: forall s e. Has Metrics s => String -> Eff s e Unit`.
- `Eff.local @Service f action` runs `action` with one service replaced by `f` applied to it, such as a logger with a longer prefix: `scoped name = Eff.local @Logger \(Logger prefix) -> Logger (prefix <> "[" <> name <> "] ")`.
- Settings such as a URL are plain arguments of the constructor, as with `http url` above.

## Resources

A resource is a value that must be released, such as a connection pool. Give it an `acquire` action and a `release` function:

```purescript
newtype Primary = Primary Pool

acquire :: forall s e. Eff s e Primary
acquire = Primary <$> open "primary"

release :: forall s e. Primary -> Eff s e Unit
release (Primary pool) = close pool
```

Use `Assembly.resource acquire release` for resources shared across the program, such as a connection pool or a server's listener. For a resource used by one action, use `Eff.bracket acquire release use`: once `acquire` succeeds, `release resource` runs even if `use` fails or the fiber is interrupted. For cleanup that needs no acquired value, use `Eff.finally cleanup action`.

Use `Eff.bracketExit acquire release use` when cleanup depends on the outcome. It calls `release resource exit` with the outcome before cleanup. For a transaction, commit on `Succeeded value` and roll back on `Failed error`, `Died exception`, or `Cancelled`.

If the action succeeds, a cleanup failure becomes the result. If both fail, a defect (`Died`) takes precedence over cancellation (`Cancelled`), which takes precedence over a typed failure (`Failed`). For two typed failures or two defects, the action's error wins. Report cleanup errors inside `release` if you need to see both.

## Write actions

`Iris.Effect.Eff` provides the operations for errors, callbacks, and concurrency. `Eff` has no `MonadEffect` instance, so lift an `Effect` with `Eff.liftEffect`.

- Errors: `Eff.fail e` fails with a typed error, `Eff.catch action handler` recovers from one, `Eff.attempt action` returns an `Either`, and `Eff.mapError f action` changes the error type. An exception thrown by `Effect` code is a defect, not a typed error, and `Eff.catch` cannot recover from it.
- Callbacks: `Eff.async register` suspends the fiber until a JavaScript callback answers. `register` takes a callback of type `Either e a -> Effect Unit` and returns `Effect (Eff s e Unit)`: it registers the callback in `Effect` and returns an `Eff` action that cancels the pending work if the fiber is interrupted. The callback may run during registration, and only its first call counts:

  ```purescript
  sleep :: forall s e. Int -> Eff s e Unit
  sleep milliseconds = Eff.async \done -> do
    timer <- setTimeout milliseconds (done (Right unit))
    pure (Eff.liftEffect (clearTimeout timer))
  ```

  If you store a callback for a loop, take it out of the waiter slot before calling it. The waiting fiber can resume and install its next callback before the call returns. Clearing the slot afterwards would erase the new waiter.

- Fibers: `Eff.fork action` starts `action` in a new fiber with the same services and returns its `Fiber`. `Eff.join fiber` waits for its value and fails with its error. `Eff.await fiber` waits for its `Exit`.
- Cancellation: `Eff.kill fiber` requests interruption and waits for the fiber's finalizers. `Eff.await` on a cancelled fiber returns `Cancelled`. During `Eff.bracket` acquisition, interruption waits for `acquire` to finish without running its pending `Eff.async` canceler. If acquisition never finishes, `kill` keeps waiting.
- Supervision: fibers forked inside `Eff.supervise action` inherit the scope, including grandchildren. When `action` returns, fails, dies, or is interrupted, the scope interrupts all remaining descendants and waits for their cleanup. A child's typed failure does not fail the parent automatically.
- Parallel work: `Eff` is `Parallel` with `ParEff`, so the `parallel` package's `parTraverse`, `parSequence`, and `parallel`/`sequential` run actions at the same time with the same services. If one fails, the others are interrupted: `titles <- parTraverse Catalogue.title bookIds`.

## Assemble a program's services

An assembly is a sequence of steps in `Assembly.do`. Each step adds services, and later steps can use every service added before them:

```purescript
app = Assembly.closed Assembly.do
  Assembly.resource Primary.acquire Primary.release
  Assembly.resource Replica.acquire Replica.release
  Assembly.provide Logger.root
  Assembly.service Metrics.make
  Assembly.parallel (Catalogue.live & Inventory.live)
  Assembly.service Orders.live
  Assembly.resource (Server.listen 8080) Server.close
```

- `Assembly.resource acquire release` acquires a resource. Resources are released in reverse order when the program ends, fails, or is interrupted, and when a later step fails.
- `Assembly.service make` runs one `Eff` and adds its result.
- `Assembly.provide value` adds a ready value, such as a root logger or a mock.
- `Assembly.parallel (a & b & c)` starts services at the same time, each from the services added before the step. If one fails, the others are interrupted and every resource acquired so far is released. A service that needs another from the same group goes in a later step.
- `Assembly.closed` starts the assembly from no services, so a missing dependency is reported at the step that needs it. Close the assembly a program runs.
- An `Assembly.do` block without `Assembly.closed` starts from whatever services precede it. Use it as a step in another `Assembly.do` to reuse a group of steps.
- A signature is optional: `app :: Assembly None String (Primary & Replica & Logger & Metrics & Catalogue & Inventory & Orders & Server)`.

## Run a program

`Assembly.run app action` builds the services, runs `action` with them, and releases the resources when `action` ends, fails, or is interrupted. `action` is the whole lifetime of the program, so a server's action returns only when the server stops. Start the program with `Eff.launch`; here `error` comes from `Effect.Console` and logs the program's `String` errors:

```purescript
main :: Effect Unit
main = void $ Eff.launch { onUncaught: error } (Assembly.run app (Server.serve Routes.handle))
```

- `Eff.launch :: forall e a. { onUncaught :: e -> Effect Unit } -> Eff None e a -> Effect (Fiber e a)` calls `onUncaught` only when the program ends with a typed failure. To observe every outcome, use `Eff.run :: forall e a. Eff None e a -> (Exit e a -> Effect Unit) -> Effect (Fiber e a)`. Its callback receives `Succeeded value`, `Failed error` (a typed failure), `Died exception` (a defect), or `Cancelled` (interruption). A defect that no callback observes is rethrown in JavaScript.
- Both take an `Eff None` program, so every service the program needs comes from an assembly or `Eff.provide`.

For a JavaScript event no fiber is waiting for, such as a pool's `error` event, register an `Effect` callback when acquiring the pool and remove it on release. To run an `Eff` handler, start one `Eff.run` per event: `onError err = void $ Eff.run (Eff.provide services (report err)) observeExit`. Handle each `Exit` in `observeExit`. This starts a separate fiber outside the serve loop's supervision.

To run `Eff` for work that arrives through JavaScript callbacks, such as HTTP requests or queue messages, wait for each item with an `Eff.async` accessor and fork its handler. Forked fibers have the same services, so handlers such as `Routes.handle :: forall s. Has (Catalogue & Logger) s => Request -> Eff s String Unit` call accessors as usual:

```purescript
next :: forall s e. Has Server s => Eff s e (Maybe Request)
next = do
  server <- Eff.service @Server
  Eff.async (waitForRequest server)

serve :: forall s e. Has Server s => (Request -> Eff s e Unit) -> Eff s e Unit
serve handle = Eff.supervise loop
  where
  loop = next >>= case _ of
    Nothing -> pure unit
    Just request -> Eff.fork (handle request) *> loop
```

- `waitForRequest server` registers the callback and returns the canceler. It calls the callback with `Right (Just request)` for one request, or `Right Nothing` once the server stops taking requests.
- Handle typed failures inside `Routes.handle` with `Eff.catch` so the client gets a response. The loop discards each handler's fiber, so its failures reach neither the loop nor `onUncaught`.
- In `Server.listen`, register Node handlers for SIGINT and SIGTERM. On the first signal, mark the server stopped, stop accepting requests, then take any pending `waitForRequest` callback out of its slot and call it with `Right Nothing`. If no one is waiting, the next registration must see the stopped flag and answer immediately with `Right Nothing`. Remove the signal handlers in `Server.close`.
- As written, `Nothing` ends the loop and supervision interrupts outstanding handlers. To let them finish, increment the in-flight count **before** `Eff.fork` so shutdown cannot see zero while a handler is waiting to start. Decrement it in each handler's `Eff.finally`. In the `Nothing` branch, wait for zero before returning. Node's listener `close` can finish while handlers for disconnected clients are still running.

## Test with mock services

Build a test's services as a closed assembly that provides stubs and starts real services on top of them:

```purescript
offline = Assembly.closed Assembly.do
  Assembly.provide (Replica stubPool)
  Assembly.service Metrics.make
  Assembly.service Catalogue.live

main :: Effect Unit
main = void $ Eff.run (Assembly.run offline (Catalogue.title 1)) case _ of
  Succeeded (Just "Dune") -> pure unit
  _ -> throw "Expected book 1 to be Dune"
```

`iris test` runs the test module's `main` in Node. Exit code zero passes and a non-zero exit fails. Iris.Effect has no assertion helpers. In the `Eff.run` callback, fail on a wrong value or any unsuccessful exit. The example uses `throw` from `Effect.Exception` (package `exceptions`); logging alone can leave the exit code at zero.

To test one accessor, provide its service directly: `Eff.run (Eff.provide (Environment.singleton catalogue) (Catalogue.title 1)) callback`.

After changing services or their wiring, run `iris build -p <package>` to check the assembly and its callers. If the package has tests, run `iris test -p <package>`.

## Errors and pitfalls

- `Service 'X' is not declared`: a step or function needs `X`, and nothing before it provides it. Add `X` in an earlier step, a `Has X` constraint to the function, or, inside `Eff.within`, `X` to the environment its constructor captures.
- `Service 'X' is already provided`: two steps add `X`, or two members of one `Assembly.parallel` produce `X`. Keep one, or give the second its own newtype.
- `Service 'X' conflicts with 'Y', which is already provided`: `X` and `Y` share a type constructor, such as `Cache Int` and `Cache String`. Give one its own newtype.
- `Type 'X' cannot be a service because it has no name`: wrap the record or function in a newtype.
- `Assembly.parallel expects 'Eff' actions joined with '&'`: pass constructors such as `Catalogue.live`, without `Assembly.service`, and group them with `&` from `Iris.Effect.Assembly`. Add ready values separately with `Assembly.provide`.
- `Eff.provide env action` runs `action` with exactly the services in `env`.
- `Assembly.do` takes steps, not `x <- step` binds. A bind reports kind errors such as `Could not match 'Type' with 'Services'`. Read a service in a later `Assembly.service` step instead.
- `No type class instance found for 'Show ?129'` at `Eff.run` or `Eff.launch`: a callback uses `show` on an error type that no step, action, or callback fixes. Give it a concrete type, for example `program :: Eff None String Unit`.
