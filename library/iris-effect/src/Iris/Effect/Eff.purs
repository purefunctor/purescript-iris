module Iris.Effect.Eff
  ( Eff
  , liftEffect
  , service
  , provide
  , expand
  , capture
  , within
  , call
  , local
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
  , fromExit
  , kill
  , bracket
  , bracketExit
  , finally
  , run
  , launch
  , ParEff
  ) where

import Prelude

import Control.Parallel.Class (class Parallel)
import Data.Either (Either(..))
import Data.Newtype (class Newtype, unwrap)
import Data.Symbol (class IsSymbol)
import Effect (Effect)
import Effect.Exception (throwException)
import Effect.Ref as Ref
import Iris.Effect
  (class Has, class ServiceKey, class Subset, Environment, None, Services, getService)
import Iris.Effect.Environment as Environment
import Iris.Effect.Fiber (Exit(..), Step)
import Iris.Effect.Fiber as Fiber
import Unsafe.Coerce (unsafeCoerce)

type Fiber error value = Fiber.Fiber error value

newtype Eff :: Services -> Type -> Type -> Type
newtype Eff services error value = Eff (Environment services -> Step error value)

toStep ::
  forall services error value. Environment services -> Eff services error value -> Step error value
toStep environment (Eff program) = program environment

liftEffect :: forall services error value. Effect value -> Eff services error value
liftEffect effect = Eff \_ -> Fiber.Sync effect

service :: forall @service services error. Has service services => Eff services error service
service = Eff \environment -> Fiber.Pure (getService environment)

provide ::
  forall inner outer error value. Environment inner -> Eff inner error value -> Eff outer error value
provide environment (Eff program) = Eff \_ -> program environment

expand :: forall services error value. Eff None error value -> Eff services error value
expand = provide Environment.none

capture ::
  forall @subset services error.
  Subset subset services =>
  Eff services error (Environment subset)
capture = Eff \environment -> Fiber.Pure (unsafeCoerce environment)

within ::
  forall @service inner services error value.
  Has service services =>
  Newtype service (Environment inner) =>
  Eff inner error value ->
  Eff services error value
within action = do
  environment <- unwrap <$> service @service
  provide environment action

call ::
  forall @service services error value.
  Has service services =>
  (service -> Eff None error value) ->
  Eff services error value
call operation = service @service >>= operation >>> expand

local ::
  forall @service key services error value.
  Has service services =>
  ServiceKey service key =>
  IsSymbol key =>
  (service -> service) ->
  Eff services error value ->
  Eff services error value
local function (Eff program) = Eff \environment ->
  program (Environment.update @service function environment)

fail :: forall services error value. error -> Eff services error value
fail error = Eff \_ -> Fiber.Throw error

catch ::
  forall services inner error value.
  Eff services inner value -> (inner -> Eff services error value) -> Eff services error value
catch (Eff program) handler = Eff \environment ->
  Fiber.catchStep (program environment) \error -> toStep environment (handler error)

mapError ::
  forall services inner error value.
  (inner -> error) -> Eff services inner value -> Eff services error value
mapError function program = catch program (fail <<< function)

attempt ::
  forall services inner error value.
  Eff services inner value -> Eff services error (Either inner value)
attempt program = catch (map Right program) (pure <<< Left)

async ::
  forall services error value.
  ((Either error value -> Effect Unit) -> Effect (Eff services error Unit)) ->
  Eff services error value
async register = Eff \environment -> Fiber.Async \_ callback -> do
  canceler <- register callback
  pure (deferred environment canceler)

fork ::
  forall services error other value.
  Eff services error value -> Eff services other (Fiber error value)
fork program = Eff \environment -> Fiber.forkStep (deferred environment program) identity

supervise :: forall services error value. Eff services error value -> Eff services error value
supervise program = Eff \environment -> Fiber.Supervise (deferred environment program)

join :: forall services error value. Fiber error value -> Eff services error value
join fiber = Eff \_ -> Fiber.bindStep (awaitStep fiber) exitStep

fromExit :: forall services error value. Exit error value -> Eff services error value
fromExit exit = Eff \_ -> exitStep exit

exitStep :: forall error value. Exit error value -> Step error value
exitStep = case _ of
  Succeeded value -> Fiber.Pure value
  Failed error -> Fiber.Throw error
  Cancelled -> Fiber.Cancel
  Died defect -> Fiber.Sync (throwException defect)

await ::
  forall services error other value. Fiber error value -> Eff services other (Exit error value)
await fiber = Eff \_ -> awaitStep fiber

awaitStep :: forall error other value. Fiber error value -> Step other (Exit error value)
awaitStep fiber = Fiber.bindStep wait Fiber.Sync
  where
  wait = Fiber.Async \_ callback -> do
    cancel <- Fiber.watchFiber fiber (callback <<< Right)
    pure (Fiber.Sync cancel)

kill :: forall services error other value. Fiber error value -> Eff services other Unit
kill fiber = Eff \_ -> Fiber.killStep fiber

bracket ::
  forall services error resource value.
  Eff services error resource ->
  (resource -> Eff services error Unit) ->
  (resource -> Eff services error value) ->
  Eff services error value
bracket acquire release = bracketExit acquire (\resource _ -> release resource)

bracketExit ::
  forall services error resource value.
  Eff services error resource ->
  (resource -> Exit error value -> Eff services error Unit) ->
  (resource -> Eff services error value) ->
  Eff services error value
bracketExit acquire release use = Eff \environment ->
  let
    releaseStep exit resource = toStep environment (release resource exit)
    conditions =
      { killed: releaseStep Cancelled
      , failed: releaseStep <<< Failed
      , died: releaseStep <<< Died
      , completed: releaseStep <<< Succeeded
      }
  in
    Fiber.bracketStep (toStep environment acquire) conditions (toStep environment <<< use)

finally ::
  forall services error value.
  Eff services error Unit -> Eff services error value -> Eff services error value
finally release program = bracket (pure unit) (\_ -> release) (\_ -> program)

run ::
  forall error value.
  Eff None error value ->
  (Exit error value -> Effect Unit) ->
  Effect (Fiber error value)
run program callback = do
  runtime <- Fiber.newRuntime
  fiber <- Fiber.makeFiber runtime (deferred Environment.none program)
  _ <- Fiber.joinFiber fiber callback
  pure fiber

launch ::
  forall error value.
  { onUncaught :: error -> Effect Unit } ->
  Eff None error value ->
  Effect (Fiber error value)
launch { onUncaught } program = do
  runtime <- Fiber.newRuntime
  fiber <- Fiber.makeFiber runtime (deferred Environment.none program)
  Fiber.launchFiber fiber onUncaught
  pure fiber

deferred ::
  forall services error value. Environment services -> Eff services error value -> Step error value
deferred environment (Eff program) = Fiber.deferStep \_ -> program environment

instance functorEff :: Functor (Eff services error) where
  map function program = Eff \environment -> Fiber.mapStep function (deferred environment program)

instance applyEff :: Apply (Eff services error) where
  apply function argument = Eff \environment ->
    Fiber.bindStep (deferred environment function) \apply ->
      Fiber.mapStep apply (deferred environment argument)

instance applicativeEff :: Applicative (Eff services error) where
  pure value = Eff \_ -> Fiber.Pure value

instance bindEff :: Bind (Eff services error) where
  bind program continuation = Eff \environment ->
    Fiber.bindStep (deferred environment program) \value -> toStep environment (continuation value)

instance monadEff :: Monad (Eff services error)

newtype ParEff services error value = ParEff (Eff services error value)

instance functorParEff :: Functor (ParEff services error) where
  map function (ParEff program) = ParEff (map function program)

instance applyParEff :: Apply (ParEff services error) where
  apply (ParEff function) (ParEff argument) = ParEff $ supervise do
    left <- fork function
    right <- fork argument
    async \resume -> do
      pending <- Ref.new 2
      let
        settle succeeded
          | succeeded = do
              remaining <- Ref.modify (_ - 1) pending
              when (remaining == 0) (resume (Right unit))
          | otherwise = resume (Right unit)
      detachLeft <- Fiber.joinFiber left (settle <<< isSucceeded)
      detachRight <- Fiber.joinFiber right (settle <<< isSucceeded)
      pure (liftEffect (detachLeft *> detachRight))
    kill left
    kill right
    leftExit <- await left
    rightExit <- await right
    let
      leftFirst = fromExit leftExit <*> fromExit rightExit
      rightFirst = (\value apply -> apply value) <$> fromExit rightExit <*> fromExit leftExit
    case leftExit, rightExit of
      Died _, _ -> leftFirst
      _, Died _ -> rightFirst
      Failed _, _ -> leftFirst
      _, Failed _ -> rightFirst
      _, _ -> leftFirst

instance applicativeParEff :: Applicative (ParEff services error) where
  pure value = ParEff (pure value)

instance parallelEff :: Parallel (ParEff services error) (Eff services error) where
  parallel = ParEff
  sequential (ParEff program) = program

isSucceeded :: forall error value. Exit error value -> Boolean
isSucceeded = case _ of
  Succeeded _ -> true
  _ -> false
