module Main where

import Prelude

import Control.Monad.ST as ST
import Data.Array as Array
import Data.Foldable (foldl, foldr)
import Data.Maybe (Maybe(..))
import Data.Tuple (Tuple(..))
import Effect (Effect)
import Effect.Console (log)
import Foreign.Object as Object
import Foreign.Object.ST as STObject
import Foreign.Object.ST.Unsafe (unsafeFreeze)
import Foreign.Object.Unsafe (unsafeIndex)

sample :: Object.Object Int
sample = Object.fromFoldable
  [ Tuple "zeta" 1, Tuple "10" 2, Tuple "alpha" 3, Tuple "2" 4, Tuple "01" 5, Tuple "beta" 6, Tuple "4294967295" 7, Tuple "0" 8 ]

built :: Int -> Object.Object Int
built count = ST.run do
  object <- STObject.new
  ST.for 0 count \index -> STObject.poke (show (index * 7 `mod` count)) index object
  ST.for 0 (count / 2) \index -> STObject.delete (show (index * 2)) object
  unsafeFreeze object

main :: Effect Unit
main = do
  log (show (Object.keys sample))
  log (show (Object.values sample))
  log (show sample)
  log (show (Object.lookup "alpha" sample) <> show (Object.lookup "missing" sample))
  log (show (Object.size sample) <> " " <> show (Object.isEmpty sample) <> " " <> show (Object.isEmpty (Object.empty :: Object.Object Int)))
  let updated = Object.insert "gamma" 9 (Object.delete "zeta" (Object.insert "alpha" 30 sample))
  log (show updated)
  log (show sample)
  log (show (map (_ * 2) sample))
  log (show (Object.mapWithKey (\key value -> key <> "=" <> show value) sample))
  log (show (Object.filter (_ > 3) sample))
  log (show (Object.filterKeys (\key -> key > "a") sample))
  log (show (foldl (+) 0 sample) <> " " <> foldr (\value text -> show value <> text) "" sample)
  log (show (Object.foldMaybe (\total _ value -> if value < 6 then Just (total + value) else Nothing) 0 sample))
  log (show (Object.all (\_ value -> value > 0) sample) <> show (Object.all (\key _ -> key /= "beta") sample))
  log (show (Object.union (Object.singleton "alpha" 100) sample))
  log (show (Object.toUnfoldable sample :: Array (Tuple String Int)))
  log (show (Object.alter (map (_ + 1)) "beta" sample))
  log (show (Object.update (const Nothing) "2" sample))
  log (show (Object.fromHomogeneous { b: 2, a: 1 }))
  log (show (sample == sample) <> show (sample == updated))
  log (show (unsafeIndex sample "beta"))
  let large = built 1000
  log (show (Object.size large) <> " " <> show (Array.take 5 (Object.keys large)) <> " " <> show (Object.lookup "999" large))
