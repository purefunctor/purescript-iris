module Iris.Effect.Fiber
  ( Step(..)
  , Opaque
  , BracketConditions
  , Canceler
  , Runtime
  , newRuntime
  , Exit(..)
  , Fiber
  , makeFiber
  , launchFiber
  , watchFiber
  , joinFiber
  , killFiber
  , bindStep
  , catchStep
  , bracketStep
  , mapStep
  , forkStep
  , killStep
  , deferStep
  )
  where

import Prelude

import Data.Either (Either)
import Effect (Effect)
import Effect.Exception (Error)
import Unsafe.Coerce (unsafeCoerce)

data Step error value
  = Pure value
  | Throw error
  | Cancel
  | Supervise (Step error value)
  | Sync (Effect value)
  | Fallible (Effect (Either error value))
  | Run (Effect (Step error value))
  | Async (Runtime -> (Either error value -> Effect Unit) -> Effect (Canceler error))
  | Bind (Step error Opaque) (Opaque -> Step error value)
  | Catch (Step Opaque value) (Opaque -> Step error value)
  | Bracket (Step error Opaque) (BracketConditions error Opaque value) (Opaque -> Step error value)
  | Fork (Step Opaque Opaque) (Fiber Opaque Opaque -> value)

type BracketConditions error resource result =
  { killed :: resource -> Step error Unit
  , failed :: error -> resource -> Step error Unit
  , died :: Error -> resource -> Step error Unit
  , completed :: result -> resource -> Step error Unit
  }

data Exit error value = Succeeded value | Failed error | Cancelled | Died Error

type Canceler error = Step error Unit

data Opaque

bindStep :: forall error a b. Step error a -> (a -> Step error b) -> Step error b
bindStep step continuation = Bind (unsafeCoerce step) (unsafeCoerce continuation)

catchStep ::
  forall inner error value. Step inner value -> (inner -> Step error value) -> Step error value
catchStep step handler = Catch (unsafeCoerce step) (unsafeCoerce handler)

bracketStep ::
  forall error resource value.
  Step error resource ->
  BracketConditions error resource value ->
  (resource -> Step error value) ->
  Step error value
bracketStep acquire conditions use =
  Bracket (unsafeCoerce acquire) (unsafeCoerce conditions) (unsafeCoerce use)

mapStep :: forall error a b. (a -> b) -> Step error a -> Step error b
mapStep function step = case step of
  Pure value -> Pure (function value)
  _ -> bindStep step (Pure <<< function)

forkStep ::
  forall error other value forked.
  Step error forked -> (Fiber error forked -> value) -> Step other value
forkStep child continuation = Fork (unsafeCoerce child) (unsafeCoerce continuation)

deferStep :: forall error value. (Unit -> Step error value) -> Step error value
deferStep thunk = Run (map thunk (pure unit))

foreign import data Runtime :: Type
foreign import data Fiber :: Type -> Type -> Type

foreign import newRuntime :: Effect Runtime

foreign import makeFiber ::
  forall error value. Runtime -> Step error value -> Effect (Fiber error value)

foreign import launchFiber ::
  forall error value. Fiber error value -> (error -> Effect Unit) -> Effect Unit

foreign import watchFiber ::
  forall error value.
  Fiber error value -> (Effect (Exit error value) -> Effect Unit) -> Effect (Effect Unit)

joinFiber ::
  forall error value. Fiber error value -> (Exit error value -> Effect Unit) -> Effect (Effect Unit)
joinFiber fiber callback = watchFiber fiber (\consume -> consume >>= callback)

foreign import killFiber ::
  forall error value. Fiber error value -> Effect Unit -> Effect (Effect Unit)

foreign import killStep :: forall error other value. Fiber error value -> Step other Unit
