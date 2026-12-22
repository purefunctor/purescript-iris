module Main where

import Prelude

import Data.Array as Array
import Data.Either (Either(..))
import Data.Foldable (foldM, sum)
import Data.List (List(..), (:))
import Data.List as List
import Data.Traversable (traverse)
import Data.Unfoldable (unfoldr)
import Data.Maybe (Maybe(..))
import Data.Tuple (Tuple(..))
import Effect (Effect)
import Effect.Console (log)
import Effect.Exception (catchException, message, throw, throwException, try)
import Effect.Ref as Ref
import Foreign.Object as Object
import Partial.Unsafe (unsafeCrashWith)

report :: forall a. Show a => String -> Effect a -> Effect Unit
report name action = do
  result <- try action
  log case result of
    Left error -> name <> " threw " <> message error
    Right value -> name <> " returned " <> show value

crashAt :: Int -> Int -> String
crashAt limit value
  | value == limit = unsafeCrashWith ("crash at " <> show value)
  | otherwise = "value " <> show value

compareUntil :: Int -> Int -> Int -> Ordering
compareUntil limit left right
  | left == limit = unsafeCrashWith ("compared " <> show left)
  | otherwise = compare left right

descend :: Int -> Effect Int
descend depth = do
  let label = "frame " <> show depth
  if depth == 0 then throw "bottom"
  else do
    below <- descend (depth - 1)
    log label
    pure (below + 1)

mapList :: forall a b. (a -> b) -> List a -> List b
mapList _ Nil = Nil
mapList function (head : tail) = function head : mapList function tail

overApplied :: Int -> Int -> Int -> String
overApplied first
  | first == 0 = unsafeCrashWith "over-applied"
  | otherwise = \second third -> show (first + second + third)

pure' :: forall a. (Unit -> a) -> Effect a
pure' thunk = do
  reference <- Ref.new unit
  value <- Ref.read reference
  pure (thunk value)

main :: Effect Unit
main = do
  let numbers = Array.range 0 60

  report "effect frames" (descend 40)

  report "array map" (pure' \_ -> map (crashAt 50) numbers)
  report "array mapWithIndex" (pure' \_ -> Array.mapWithIndex (\index _ -> crashAt 7 index) numbers)
  report "array apply" (pure' \_ -> [ crashAt 99, crashAt 3 ] <*> numbers)
  report "array bind" (pure' \_ -> numbers >>= \value -> [ crashAt 12 value, "more" ])
  report "array filter" (pure' \_ -> Array.filter (\value -> crashAt 9 value /= "") numbers)
  report "array partition" (pure' \_ -> (Array.partition (\value -> crashAt 9 value /= "") numbers).yes)
  report "array scanl" (pure' \_ -> Array.scanl (\text value -> text <> crashAt 5 value) "" numbers)
  report "array scanr" (pure' \_ -> Array.scanr (\value text -> text <> crashAt 55 value) "" numbers)
  report "array zipWith" (pure' \_ -> Array.zipWith (\left right -> crashAt 20 left <> show right) numbers numbers)
  report "array sortBy" (pure' \_ -> Array.sortBy (compareUntil 31) (Array.reverse numbers))
  report "array show" (pure' \_ -> show (map (\value -> Explosive value) numbers))
  report "array traverse" (traverse (\value -> if value == 33 then throw "traversed" else pure (show value)) numbers)
  report "array unfoldr" (pure' \_ -> (unfoldr (\value -> Just (Tuple (crashAt 14 value) (value + 1))) 0 :: Array String))

  report "list map" (pure' \_ -> List.length (mapList (crashAt 30) (List.range 0 40)))
  report "list foldM" (foldM (\total value -> if value == 6 then throw ("total " <> show total) else pure (total + value)) 0 (List.range 0 10))

  let object = Object.fromFoldable (map (\value -> Tuple ("key" <> show value) value) numbers)
  report "object map" (pure' \_ -> map (crashAt 21) object)
  report "object mapWithKey" (pure' \_ -> Object.mapWithKey (\key value -> key <> crashAt 22 value) object)
  report "object fold" (pure' \_ -> Object.fold (\text key value -> text <> key <> crashAt 23 value) "" object)
  report "object toArray" (pure' \_ -> Object.toArrayWithKey (\key value -> key <> crashAt 24 value) object)

  report "over-application" (pure' \_ -> map (\value -> overApplied value 1 2) (Array.reverse (Array.range 0 3)))

  report "self reference" (Ref.newWithSelf (\_ -> crashAt 0 0) >>= Ref.read)

  report "nested handlers" do
    catchException (\error -> throwException error) do
      catchException (\error -> throw ("rethrown " <> message error)) (descend 3)

  report "after everything" (pure (sum numbers))

newtype Explosive = Explosive Int

instance Show Explosive where
  show (Explosive value) = crashAt 11 value
