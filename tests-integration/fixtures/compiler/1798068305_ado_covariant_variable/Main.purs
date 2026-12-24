module Main where

import Prelude

import Data.Maybe (Maybe(..))
import Effect (Effect)

type Items a = Array a

both :: (forall a. Array a) -> String
both items = show (items <> [ 1 ]) <> show (items <> [ "a" ])

newItems :: forall a. Effect (Array a)
newItems = pure []

newNested :: forall a. Effect (Array (Array a))
newNested = pure [ [] ]

newRecord :: forall a. Effect { items :: Array a, count :: Int }
newRecord = pure { items: [], count: 1 }

newThunk :: forall a. Effect (Unit -> Array a)
newThunk = pure (\_ -> [])

newSynonym :: forall a. Effect (Items a)
newSynonym = pure []

inCase :: Effect String
inCase = ado
  items <- newItems
  in case items of
    (empty :: forall a. Array a) -> both empty

inLet :: Effect String
inLet = ado
  items <- newItems
  in
    let
      (empty :: forall a. Array a) = items
    in
      both empty

inGuard :: Effect String
inGuard = ado
  items <- newItems
  in case unit of
    _ | (empty :: forall a. Array a) <- items -> both empty

nested :: Effect String
nested = ado
  items <- newNested
  in case items of
    (empty :: forall a. Array (Array a)) -> show (empty <> [ [ 1 ] ]) <> show (empty <> [ [ "a" ] ])

recordField :: Effect String
recordField = ado
  { items, count } <- newRecord
  in case items of
    (empty :: forall a. Array a) -> both empty <> show count

wholeRecord :: Effect String
wholeRecord = ado
  record <- newRecord
  in case record of
    (empty :: forall a. { items :: Array a, count :: Int }) -> both empty.items <> show empty.count

functionResult :: Effect String
functionResult = ado
  thunk <- newThunk
  in case thunk of
    (make :: forall a. Unit -> Array a) -> both (make unit)

synonym :: Effect String
synonym = ado
  items <- (newSynonym :: forall a. Effect (Items a))
  in case items of
    (empty :: forall a. Array a) -> both empty

otherStatement :: Effect String
otherStatement = ado
  items <- newItems
  count <- pure 1
  in case items of
    (empty :: forall a. Array a) -> both empty <> show count

none :: forall a. Unit -> Array a
none _ = []

localAdo :: Effect String
localAdo = case none unit of
  items ->
    let
      run _ = ado
        others <- pure items
        in others
    in case items of
      (empty :: forall a. Array a) -> map (\others -> both empty <> show (map (const 1) others)) (run unit)

twoForalls :: Effect String
twoForalls = ado
  items <- newItems
  in case { items, nothing: Nothing } of
    (shared :: forall a b. { items :: Array a, nothing :: Maybe b }) -> both shared.items
