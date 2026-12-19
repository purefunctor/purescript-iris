module Iris.Effect.Environment
  ( none
  , singleton
  , insert
  , union
  , update
  , class Join
  , join
  , (&)
  ) where

import Data.Symbol (class IsSymbol, reflectSymbol)
import Iris.Effect (class Extend, class Has, class ServiceKey, class Singleton, Environment, None, Services, getService)
import Type.Proxy (Proxy(..))

foreign import none :: Environment None

foreign import insertKey ::
  forall service input output. String -> service -> Environment input -> Environment output

foreign import unionUnsafe ::
  forall left right output. Environment left -> Environment right -> Environment output

singleton ::
  forall service key services.
  ServiceKey service key =>
  IsSymbol key =>
  Singleton service services =>
  service ->
  Environment services
singleton service = insertKey (reflectSymbol (Proxy :: Proxy key)) service none

insert ::
  forall service key added input output.
  ServiceKey service key =>
  IsSymbol key =>
  Singleton service added =>
  Extend input added output =>
  service ->
  Environment input ->
  Environment output
insert service = insertKey (reflectSymbol (Proxy :: Proxy key)) service

union ::
  forall left right output.
  Extend left right output =>
  Environment left ->
  Environment right ->
  Environment output
union = unionUnsafe

update ::
  forall @service key services.
  Has service services =>
  ServiceKey service key =>
  IsSymbol key =>
  (service -> service) ->
  Environment services ->
  Environment services
update function environment =
  insertKey (reflectSymbol (Proxy :: Proxy key)) (function (getService environment)) environment

class Join :: Type -> Type -> Services -> Constraint
class Join left right services | left right -> services where
  join :: left -> right -> Environment services

infixr 4 join as &

instance
  ( Extend left right services
  ) =>
  Join (Environment left) (Environment right) services where
  join = union

else instance
  ( ServiceKey right key
  , IsSymbol key
  , Singleton right added
  , Extend left added services
  ) =>
  Join (Environment left) right services where
  join environment service = insert service environment

else instance
  ( ServiceKey left key
  , IsSymbol key
  , Singleton left added
  , Extend right added services
  ) =>
  Join left (Environment right) services where
  join service environment = insert service environment

else instance
  ( ServiceKey left leftKey
  , IsSymbol leftKey
  , Singleton left leftAdded
  , ServiceKey right rightKey
  , IsSymbol rightKey
  , Singleton right rightAdded
  , Extend rightAdded leftAdded services
  ) =>
  Join left right services where
  join left right = insert left (singleton right)
