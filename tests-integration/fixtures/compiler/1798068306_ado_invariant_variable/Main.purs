module Main where

import Prelude

import Data.Maybe (Maybe(..))
import Effect (Effect)
import Effect.Console (log)
import Effect.Ref (Ref)
import Effect.Ref as Ref
import Effect.Unsafe (unsafePerformEffect)

type Cell a = Ref (Array a)

type Access a = { get :: Unit -> Array a, set :: Array a -> Effect Unit }

newCell :: forall a. Effect (Cell a)
newCell = Ref.new []

newAccess :: forall a. Effect (Access a)
newAccess = do
  cell <- Ref.new []
  pure { get: \_ -> unsafePerformEffect (Ref.read cell), set: \items -> Ref.write items cell }

newKeeper :: forall a. Effect (a -> Effect a)
newKeeper = do
  cell <- Ref.new []
  pure \value -> do
    Ref.modify_ (_ <> [ value ]) cell
    pure value

use :: (forall a. Cell a) -> Effect Unit
use cell = do
  Ref.write [ 1 ] cell
  items :: Array String <- Ref.read cell
  log (show items)

cellInCase :: Effect Unit
cellInCase = join ado
  cell <- newCell
  in case cell of
    (shared :: forall a. Ref (Array a)) -> use shared

cellInRecord :: Effect Unit
cellInRecord = join ado
  record <- map { cell: _ } newCell
  in case record of
    (shared :: forall a. { cell :: Ref (Array a) }) -> use shared.cell

cellFromFunction :: Effect Unit
cellFromFunction = join ado
  thunk <- map (\cell _ -> cell) newCell
  in case thunk of
    (shared :: forall a. Unit -> Ref (Array a)) -> use (shared unit)

functionArgument :: Effect Unit
functionArgument = join ado
  access <- newAccess
  in case access of
    (shared :: forall a. { get :: Unit -> Array a, set :: Array a -> Effect Unit }) -> do
      shared.set [ 1 ]
      log (show (shared.get unit :: Array String))

keeper :: Effect Unit
keeper = join ado
  keep <- newKeeper
  in case keep of
    (shared :: forall a. a -> Effect a) -> do
      _ <- shared 1
      text <- shared "a"
      log text

data Box a = Box a

newItems :: forall a. Effect (Array a)
newItems = pure []

same :: forall a. a -> a -> Unit
same _ _ = unit

cellFromItems :: Effect Unit
cellFromItems = join ado
  items <- newItems
  in do
    cell <- Ref.new items
    case cell of
      (shared :: forall a. Ref (Array a)) -> use shared

cellBesideItems :: Effect Unit
cellBesideItems = join ado
  items <- newItems
  in do
    cell <- Ref.new items
    let
      go other _ 1 = const (pure unit) (same other (Box cell))
      go (Box (shared :: forall a. Ref (Array a))) (_ :: forall a. Array a) _ = use shared
    go (Box cell) [] 0

twoForalls :: Effect Unit
twoForalls = join ado
  cell <- newCell
  in case { cell, nothing: Nothing } of
    (shared :: forall a b. { cell :: Ref (Array a), nothing :: Maybe b }) -> use shared.cell

mixed :: Effect Unit
mixed = join ado
  items <- newItems
  cell <- newCell
  in case { items, cell } of
    (shared :: forall a b. { items :: Array a, cell :: Ref (Array b) }) -> use shared.cell

rowTail :: (forall r. Effect { count :: Int | r }) -> Effect Int
rowTail action = ado
  record <- action
  in case record of
    (shared :: forall r. { count :: Int | r }) -> shared.count

rowKind :: (forall r. Effect (Record r)) -> Effect Int
rowKind action = ado
  record <- action
  in case record of
    (shared :: forall r. Record r) -> shared.count

both :: (forall a. Array a) -> String
both items = show (items <> [ 1 ]) <> show (items <> [ "a" ])

data Tagged :: forall k. k -> Type
data Tagged a = Tagged

kindOnly :: Effect String
kindOnly = ado
  items <- newItems
  in case { items, tag: Tagged } of
    (shared :: forall a. { items :: Array a, tag :: Tagged (Tagged :: a -> Type) }) -> both shared.items

wrap :: forall a. Array a -> Array (Array a)
wrap items = [ items ]

count :: Array (forall a. Array a) -> Int
count _ = 1

withoutPattern :: Effect Int
withoutPattern = ado
  items <- newItems
  in count (wrap items)

onlyLet :: Effect String
onlyLet = join ado
  let one = 1
  in do
    items <- newItems
    case items of
      (shared :: forall a. Array a) -> pure (both shared <> show one)
