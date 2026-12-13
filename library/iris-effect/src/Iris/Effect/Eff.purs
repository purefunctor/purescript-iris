module Iris.Effect.Eff
  ( Eff
  , liftEffect
  , service
  , provide
  , fail
  , catch
  , mapError
  , attempt
  , async
  , Fiber
  , fork
  , supervise
  , join
  , await
  , kill
  , bracket
  , finally
  , run
  , launch
  ) where

import Prelude

import Data.Either (Either(..))
import Effect (Effect)
import Effect.Exception (throwException)
import Iris.Effect (class Has, getService)
import Iris.Effect.Fiber (Exit(..), Step)
import Iris.Effect.Fiber as Fiber

type Fiber error value = Fiber.Fiber error value

newtype Eff :: Type -> Row Type -> Type -> Type
newtype Eff error services value = Eff (Record services -> Step error value)

toStep ::
  forall error services value. Record services -> Eff error services value -> Step error value
toStep environment (Eff program) = program environment

liftEffect :: forall error services value. Effect value -> Eff error services value
liftEffect effect = Eff \_ -> Fiber.Sync effect

service :: forall @service error services. Has service services => Eff error services service
service = Eff \environment -> Fiber.Pure (getService environment)

provide ::
  forall error inner outer value. Record inner -> Eff error inner value -> Eff error outer value
provide environment (Eff program) = Eff \_ -> program environment

fail :: forall error services value. error -> Eff error services value
fail error = Eff \_ -> Fiber.Throw error

catch ::
  forall inner error services value.
  Eff inner services value -> (inner -> Eff error services value) -> Eff error services value
catch (Eff program) handler = Eff \environment ->
  Fiber.catchStep (program environment) \error -> toStep environment (handler error)

mapError ::
  forall inner error services value.
  (inner -> error) -> Eff inner services value -> Eff error services value
mapError function program = catch program (fail <<< function)

attempt ::
  forall inner error services value.
  Eff inner services value -> Eff error services (Either inner value)
attempt program = catch (map Right program) (pure <<< Left)

async ::
  forall error services value.
  ((Either error value -> Effect Unit) -> Effect (Eff error services Unit)) ->
  Eff error services value
async register = Eff \environment -> Fiber.Async \_ callback -> do
  canceler <- register callback
  pure (deferred environment canceler)

fork ::
  forall error other services value.
  Eff error services value -> Eff other services (Fiber error value)
fork program = Eff \environment -> Fiber.forkStep (deferred environment program) identity

supervise :: forall error services value. Eff error services value -> Eff error services value
supervise program = Eff \environment -> Fiber.Supervise (deferred environment program)

join :: forall error services value. Fiber error value -> Eff error services value
join fiber = Eff \_ -> Fiber.bindStep (awaitStep fiber) case _ of
  Succeeded value -> Fiber.Pure value
  Failed error -> Fiber.Throw error
  Cancelled -> Fiber.Cancel
  Died defect -> Fiber.Sync (throwException defect)

await ::
  forall error other services value. Fiber error value -> Eff other services (Exit error value)
await fiber = Eff \_ -> awaitStep fiber

awaitStep :: forall error other value. Fiber error value -> Step other (Exit error value)
awaitStep fiber = Fiber.Async \_ callback -> do
  cancel <- Fiber.joinFiber fiber \exit -> callback (Right exit)
  pure (Fiber.Sync cancel)

kill :: forall error other services value. Fiber error value -> Eff other services Unit
kill fiber = Eff \_ -> Fiber.killStep fiber

bracket ::
  forall error services resource value.
  Eff error services resource ->
  (resource -> Eff error services Unit) ->
  (resource -> Eff error services value) ->
  Eff error services value
bracket acquire release use = Eff \environment ->
  let
    releaseStep resource = toStep environment (release resource)
    conditions =
      { killed: releaseStep
      , failed: \_ -> releaseStep
      , died: \_ -> releaseStep
      , completed: \_ -> releaseStep
      }
  in
    Fiber.bracketStep (toStep environment acquire) conditions (toStep environment <<< use)

finally ::
  forall error services value.
  Eff error services Unit -> Eff error services value -> Eff error services value
finally release program = bracket (pure unit) (\_ -> release) (\_ -> program)

run ::
  forall error services value.
  Record services ->
  Eff error services value ->
  (Exit error value -> Effect Unit) ->
  Effect (Fiber error value)
run environment program callback = do
  runtime <- Fiber.newRuntime
  fiber <- Fiber.makeFiber runtime (deferred environment program)
  _ <- Fiber.joinFiber fiber callback
  pure fiber

launch ::
  forall error services value.
  { onUncaught :: error -> Effect Unit } ->
  Record services ->
  Eff error services value ->
  Effect (Fiber error value)
launch { onUncaught } environment program = do
  runtime <- Fiber.newRuntime
  fiber <- Fiber.makeFiber runtime (deferred environment program)
  Fiber.launchFiber fiber onUncaught
  pure fiber

deferred ::
  forall error services value. Record services -> Eff error services value -> Step error value
deferred environment (Eff program) = Fiber.deferStep \_ -> program environment

instance functorEff :: Functor (Eff error services) where
  map function program = Eff \environment -> Fiber.mapStep function (deferred environment program)

instance applyEff :: Apply (Eff error services) where
  apply function argument = Eff \environment ->
    Fiber.bindStep (deferred environment function) \apply ->
      Fiber.mapStep apply (deferred environment argument)

instance applicativeEff :: Applicative (Eff error services) where
  pure value = Eff \_ -> Fiber.Pure value

instance bindEff :: Bind (Eff error services) where
  bind program continuation = Eff \environment ->
    Fiber.bindStep (deferred environment program) \value -> toStep environment (continuation value)

instance monadEff :: Monad (Eff error services)
