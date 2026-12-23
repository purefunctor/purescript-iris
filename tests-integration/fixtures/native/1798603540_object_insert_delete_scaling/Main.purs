module Main where

import Prelude

import Control.Monad.ST as ST
import Control.Monad.ST.Global (Global, toEffect)
import Data.Array (index, (..))
import Data.Foldable (for_)
import Effect (Effect)
import Effect.Console (log)
import Effect.Unsafe (unsafePerformEffect)
import Foreign.Object as Object
import Foreign.Object.ST as STObject
import Foreign.Object.ST.Unsafe (unsafeFreeze)

ascending :: Int -> Object.Object String
ascending count = ST.run do
  object <- STObject.new
  ST.for 0 count \index -> STObject.poke (show index) (show index) object
  unsafeFreeze object

descendingAfterName :: Int -> Object.Object String
descendingAfterName count = ST.run do
  object <- STObject.new
  _ <- STObject.poke "name" "first" object
  ST.for 0 count \index -> STObject.poke (show (count - index)) ("v" <> show index) object
  unsafeFreeze object

insertThenDelete :: Int -> Object.Object String
insertThenDelete count = ST.run do
  object <- STObject.new
  ST.for 0 count \index -> STObject.poke ("k" <> show index) (show index) object
  ST.for 0 count \index -> when (index `mod` 1000 /= 7) do
    void (STObject.delete ("k" <> show index) object)
  _ <- STObject.poke "3" "three" object
  _ <- STObject.poke "k7" "replaced" object
  unsafeFreeze object

cache :: STObject.STObject Global String
cache = unsafePerformEffect (toEffect STObject.new)

main :: Effect Unit
main = do
  let up = ascending 100000
  log (show (Object.size up) <> " " <> show (Object.lookup "99999" up))
  let down = descendingAfterName 50000
  let keys = Object.keys down
  log (show (Object.size down) <> " " <> show (map (index keys) [ 0, 49999, 50000 ]))
  let thinned = insertThenDelete 100000
  log (show (Object.size thinned))
  log (show (Object.toUnfoldable thinned :: Array _))

  for_ (1 .. 20) \position -> toEffect (STObject.poke ("key" <> show position) ("value" <> show position) cache)
  _ <- toEffect (STObject.delete "key3" cache)
  frozen <- toEffect (unsafeFreeze cache)
  log (show (Object.keys frozen))
  log (show (Object.lookup "key20" frozen))
