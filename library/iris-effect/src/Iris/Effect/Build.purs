module Iris.Effect.Build
  ( Build
  , ParBuild
  , lift
  , liftEffect
  , resource
  , shared
  , sharedKeyed
  , memoize
  , fresh
  , provide
  , run
  ) where

import Prelude

import Control.Alt ((<|>))
import Control.Parallel.Class (class Parallel)
import Data.Either (Either(..))
import Data.Maybe (Maybe(..), fromMaybe)
import Effect (Effect)
import Effect.Exception (Error, throwException)
import Effect.Ref (Ref)
import Effect.Ref as Ref
import Iris.Effect.Eff (Eff, Fiber)
import Iris.Effect.Eff as Eff
import Iris.Effect.Fiber (Exit(..))
import Iris.Effect.Fiber as Fiber
import Iris.Unique (Key, class Unique, unique)

foreign import data Cache :: Type -> Type
type role Cache nominal

foreign import newCache :: forall error. Effect (Cache error)
foreign import newKey :: forall value. Effect (Key value)
foreign import lookup ::
  forall error value result.
  Cache error -> Key value -> (Fiber error value -> result) -> result -> Effect result
foreign import remember ::
  forall error value. Cache error -> Key value -> Fiber error value -> Effect Unit

type Scope services error =
  { cache :: Cache error
  , releases :: Ref (Eff services error Unit)
  , failure :: Ref (Maybe (Eff services error Unit))
  , defect :: Ref (Maybe Error)
  }

newtype Build services error value = Build (Scope services error -> Eff services error value)

newtype ParBuild services error value = ParBuild (Build services error value)

lift :: forall services error value. Eff services error value -> Build services error value
lift action = Build \scope -> admit scope *> action

liftEffect :: forall services error value. Effect value -> Build services error value
liftEffect = lift <<< Eff.liftEffect

admit :: forall services error. Scope services error -> Eff services error Unit
admit scope = Eff.liftEffect (Ref.read scope.failure) >>= fromMaybe (pure unit)

protected :: forall services error value. Eff services error value -> Eff services error value
protected action = Eff.bracket action (\_ -> pure unit) pure

resource ::
  forall services error value.
  Eff services error value -> (value -> Eff services error Unit) -> Build services error value
resource open close = Build \scope -> do
  admit scope
  protected do
    value <- open
    let release = pure unit >>= \_ -> close value
    Eff.liftEffect (Ref.modify_ (\rest -> Eff.finally rest release) scope.releases)
    pure value

shared ::
  forall services error value.
  Unique value => Build services error value -> Build services error value
shared = sharedKeyed unique

memoize ::
  forall services error value.
  Build services error value -> Build services error (Build services error value)
memoize recipe = do
  key <- liftEffect newKey
  pure (sharedKeyed key recipe)

sharedKeyed ::
  forall services error value.
  Key value -> Build services error value -> Build services error value
sharedKeyed key (Build build) = Build \scope -> do
  cached <- Eff.liftEffect (lookup scope.cache key Just Nothing)
  case cached of
    Just fiber -> Eff.join fiber
    Nothing -> start scope (remember scope.cache key) (build scope) >>= Eff.join

fresh :: forall services error value. Build services error value -> Build services error value
fresh (Build build) = Build \scope -> do
  cache <- Eff.liftEffect newCache
  build (scope { cache = cache })

provide ::
  forall inner outer error value.
  Build outer error (Record inner) -> Eff inner error value -> Build outer error value
provide dependencies make = do
  services <- dependencies
  lift (Eff.provide services make)

run ::
  forall inner outer error value.
  Build outer error (Record inner) -> Eff inner error value -> Eff outer error value
run (Build build) action =
  let
    allocate = Eff.liftEffect do
      cache <- newCache
      releases <- Ref.new (pure unit)
      failure <- Ref.new Nothing
      defect <- Ref.new Nothing
      pure { cache, releases, failure, defect }
    release scope = do
      cleanup <- Eff.liftEffect (Ref.read scope.releases)
      defect <- Eff.liftEffect (Ref.read scope.defect)
      case defect of
        Nothing -> cleanup
        Just error -> Eff.finally cleanup (Eff.liftEffect (throwException error))
  in
    Eff.bracket allocate release \scope -> Eff.supervise do
      services <- build scope
      admit scope
      Eff.provide services action

start ::
  forall services error value.
  Scope services error ->
  (Fiber error value -> Effect Unit) ->
  Eff services error value ->
  Eff services error (Fiber error value)
start scope publish action = do
  admit scope
  protected do
    gate <- Eff.liftEffect (Ref.new (pure unit))
    fiber <- Eff.fork do
      Eff.async \resume -> do
        Ref.write (resume (Right unit)) gate
        pure (pure unit)
      admit scope
      action
    Eff.liftEffect do
      _ <- Fiber.joinFiber fiber \exit -> case exit of
        Succeeded _ -> pure unit
        _ -> do
          Ref.modify_ (_ <|> Just (void (Eff.join fiber))) scope.failure
          case exit of
            Died error -> Ref.modify_ (_ <|> Just error) scope.defect
            _ -> pure unit
      publish fiber
      join (Ref.read gate)
    pure fiber

instance functorBuild :: Functor (Build services error) where
  map function (Build build) = Build \scope -> map function (build scope)

instance applyBuild :: Apply (Build services error) where
  apply (Build left) (Build right) = Build \scope -> left scope <*> right scope

instance applicativeBuild :: Applicative (Build services error) where
  pure value = Build \_ -> pure value

instance bindBuild :: Bind (Build services error) where
  bind (Build build) next = Build \scope -> do
    value <- build scope
    case next value of
      Build continue -> continue scope

instance monadBuild :: Monad (Build services error)

instance functorParBuild :: Functor (ParBuild services error) where
  map function (ParBuild build) = ParBuild (map function build)

instance applyParBuild :: Apply (ParBuild services error) where
  apply (ParBuild (Build left)) (ParBuild (Build right)) = ParBuild $ Build \scope -> do
    function <- start scope (\_ -> pure unit) (left scope)
    argument <- start scope (\_ -> pure unit) (right scope)
    Eff.async \resume -> do
      let ready = resume (Right unit)
      detachLeft <- Fiber.joinFiber function (\_ -> ready)
      detachRight <- Fiber.joinFiber argument (\_ -> ready)
      pure (Eff.liftEffect (detachLeft *> detachRight))
    admit scope
    Eff.join function <*> Eff.join argument

instance applicativeParBuild :: Applicative (ParBuild services error) where
  pure value = ParBuild (pure value)

instance parallelBuild :: Parallel (ParBuild services error) (Build services error) where
  parallel = ParBuild
  sequential (ParBuild build) = build
