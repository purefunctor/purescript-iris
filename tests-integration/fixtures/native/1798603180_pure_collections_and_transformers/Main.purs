module Main where

import Prelude

import Control.Monad.Rec.Class (Step(..), tailRec, tailRecM)
import Control.Monad.State (State, StateT, evalState, execStateT, get, modify_, put, runState)
import Control.Monad.Reader (ReaderT, ask, runReaderT)
import Control.Monad.Writer (Writer, runWriter, tell)
import Control.Monad.Except (ExceptT, runExceptT, throwError)
import Data.Either (Either(..))
import Data.Foldable (foldl, foldr, sum)
import Data.List (List(..), (:))
import Data.List as List
import Data.Map as Map
import Data.Maybe (Maybe(..))
import Data.Set as Set
import Data.Tuple (Tuple(..))
import Effect (Effect)
import Effect.Class (liftEffect)
import Effect.Console (log)

countdown :: Int -> Int
countdown = tailRec go
  where
  go n
    | n <= 0 = Done n
    | otherwise = Loop (n - 1)

counter :: State Int Int
counter = do
  modify_ (_ + 1)
  modify_ (_ * 10)
  n <- get
  put (n + 2)
  pure n

loggedSum :: List Int -> Writer (Array String) Int
loggedSum = foldl step (pure 0)
  where
  step acc x = do
    total <- acc
    tell [ "add " <> show x ]
    pure (total + x)

safeDivide :: Int -> Int -> ExceptT String (ReaderT Int Effect) Int
safeDivide _ 0 = throwError "divide by zero"
safeDivide x y = do
  offset <- ask
  liftEffect (log ("offset " <> show offset))
  pure (x / y + offset)

stateLoop :: StateT Int Effect Unit
stateLoop = tailRecM step 0
  where
  step n
    | n >= 5 = pure (Done unit)
    | otherwise = do
        modify_ (_ + n)
        pure (Loop (n + 1))

main :: Effect Unit
main = do
  let list = List.fromFoldable [ 5, 3, 8, 1, 9, 2 ]
  log (show list)
  log (show (List.sort list))
  log (show (List.reverse list))
  log (show (List.filter (_ > 3) list))
  log (show (map (_ * 2) list))
  log (show (foldr (:) Nil list))
  log (show (List.zip list (List.range 1 6)))
  log (show (List.head list) <> " " <> show (List.last list))
  log (show (sum (List.range 1 100000)))

  let map = Map.fromFoldable [ Tuple "b" 2, Tuple "a" 1, Tuple "c" 3 ]
  log (show map)
  log (show (Map.lookup "b" map) <> " " <> show (Map.lookup "z" map))
  log (show (Map.toUnfoldable (Map.insert "d" 4 (Map.delete "a" map)) :: Array (Tuple String Int)))
  log (show (Map.size (Map.fromFoldable (map' 10000))))
  log (show (Set.toUnfoldable (Set.fromFoldable [ 3, 1, 3, 2, 1 ]) :: Array Int))
  log (show (Map.unionWith (+) map (Map.singleton "c" 10)))

  log (show (countdown 1000000))
  log (show (runState counter 4))
  log (show (evalState counter 0))
  log (show (runWriter (loggedSum list)))
  ok <- runReaderT (runExceptT (safeDivide 10 3)) 100
  log (show ok)
  failed <- runReaderT (runExceptT (safeDivide 10 0)) 100
  log (show (failed :: Either String Int))
  final <- execStateT stateLoop 0
  log (show final)
  where
  map' n = map (\i -> Tuple (i * 7919 `mod` n) i) (List.range 1 n)
