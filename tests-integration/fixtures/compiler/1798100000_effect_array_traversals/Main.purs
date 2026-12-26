module Main where

import Prelude

import Control.Monad.ST as ST
import Control.Monad.ST.Ref as STRef
import Data.Array as Array
import Data.Foldable (for_, sequence_, traverse_)
import Effect (Effect)
import Effect.Exception (throw)
import Effect.Ref (Ref)
import Effect.Ref as Ref

foreign import mark :: forall value. String -> value -> value

fresh :: Effect (Ref Int)
fresh = Ref.new 0

forConstruction :: Ref Int -> Array Int -> Effect Unit
forConstruction counter elements = for_ (mark "elements" elements) \element ->
  mark ("element " <> show element) (Ref.modify_ (_ + element) counter)

traverseArgumentOrder :: (Int -> Effect Unit) -> Array Int -> Effect Unit
traverseArgumentOrder function elements =
  traverse_ (mark "function" function) (mark "elements" elements)

traverseResults :: Ref Int -> Array Int -> Effect Unit
traverseResults counter elements = traverse_ (\element -> Ref.modify (_ + element) counter) elements

traversePartial :: Ref Int -> Array Int -> Effect Unit
traversePartial counter = traverse_ \element -> Ref.modify_ (_ + element) counter

sequenceSaturated :: Array (Effect Unit) -> Effect Unit
sequenceSaturated actions = sequence_ actions

forThrows :: Ref Int -> Effect Unit
forThrows counter = for_ [ 1, 2, 3 ] \element -> do
  when (element == 2) (throw "two")
  Ref.modify_ (_ + element) counter

forRange :: Ref Int -> Int -> Effect Unit
forRange counter count = for_ (Array.range 1 count) \element -> Ref.modify_ (_ + element) counter

stSum :: Array Int -> Int
stSum elements = ST.run do
  total <- STRef.new 0
  for_ elements \element -> STRef.modify (_ + element) total
  STRef.read total
