module Iris.Effect.Assembly
  ( Assembly
  , closed
  , run
  , resource
  , service
  , provide
  , parallel
  , discard
  , Both(..)
  , (&)
  , class Group
  , group
  ) where

import Prelude hiding (discard)

import Control.Parallel.Class as Parallel
import Data.Symbol (class IsSymbol, reflectSymbol)
import Iris.Effect (class Extend, class ServiceKey)
import Iris.Effect.Eff (Eff, ParEff)
import Iris.Effect.Eff as Eff
import Prim.Row as Row
import Prim.TypeError (class Fail, Above, Quote, Text)
import Type.Proxy (Proxy(..))
import Unsafe.Coerce (unsafeCoerce)

newtype Assembly :: Type -> Row Type -> Row Type -> Type
newtype Assembly error input output =
  Assembly (forall result. Record input -> (Record output -> Eff () error result) -> Eff () error result)

data Both left right = Both left right

infixr 4 Both as &

foreign import insert :: forall value input output. String -> value -> Record input -> Record output

foreign import union :: forall left right output. Record left -> Record right -> Record output

closed :: forall error output. Assembly error () output -> Assembly error () output
closed assembly = assembly

run :: forall error output outer value. Assembly error () output -> Eff output error value -> Eff outer error value
run (Assembly build) action = Eff.provide {} (build {} \environment -> Eff.provide environment action)

resource ::
  forall value key added error input output.
  ServiceKey value key =>
  IsSymbol key =>
  Row.Cons key value () added =>
  Extend input added output =>
  Eff input error value ->
  (value -> Eff input error Unit) ->
  Assembly error input output
resource acquire release = Assembly \environment continue ->
  Eff.bracket (Eff.provide environment acquire) (Eff.provide environment <<< release) \value ->
    continue (insert (reflectSymbol (Proxy :: Proxy key)) value environment)

service ::
  forall value key added error input output.
  ServiceKey value key =>
  IsSymbol key =>
  Row.Cons key value () added =>
  Extend input added output =>
  Eff input error value ->
  Assembly error input output
service make = Assembly \environment continue -> do
  value <- Eff.provide environment make
  continue (insert (reflectSymbol (Proxy :: Proxy key)) value environment)

provide ::
  forall value key added error input output.
  ServiceKey value key =>
  IsSymbol key =>
  Row.Cons key value () added =>
  Extend input added output =>
  value ->
  Assembly error input output
provide value = Assembly \environment continue ->
  continue (insert (reflectSymbol (Proxy :: Proxy key)) value environment)

parallel ::
  forall services added error input output.
  Group services input error added =>
  Extend input added output =>
  services ->
  Assembly error input output
parallel services = Assembly \environment continue -> do
  added <- Eff.provide environment (Parallel.sequential (group services))
  continue (union added environment)

discard ::
  forall error input middle output.
  Assembly error input middle ->
  (Unit -> Assembly error middle output) ->
  Assembly error input output
discard (Assembly first) next = Assembly \environment continue ->
  first environment \middle -> case next unit of
    Assembly second -> second middle continue

class Group :: Type -> Row Type -> Type -> Row Type -> Constraint
class Group services input error added | services -> input error added where
  group :: services -> ParEff input error (Record added)

instance
  ( Group left input error leftAdded
  , Group right input error rightAdded
  , Row.Union leftAdded rightAdded added
  ) =>
  Group (Both left right) input error added where
  group (Both left right) = union <$> group left <*> group right

else instance
  ( ServiceKey value key
  , IsSymbol key
  , Row.Cons key value () added
  ) =>
  Group (Eff input error value) input error added where
  group make = (\value -> insert (reflectSymbol (Proxy :: Proxy key)) value {}) <$> Parallel.parallel make

else instance
  ( Fail
      ( Above
          (Text "Assembly.parallel expects service constructors joined with '&', but found:")
          (Quote services)
      )
  ) =>
  Group services input error added where
  group _ = unsafeCoerce unit
