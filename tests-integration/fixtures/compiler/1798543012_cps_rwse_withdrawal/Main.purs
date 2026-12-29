module Main where

import Prelude

import Control.Monad.Error.Class (throwError)
import Control.Monad.Reader.Class (ask)
import Control.Monad.State.Class (get, put)
import Control.Monad.Writer.Class (tell)
import Data.Either (either)
import Data.Tuple.Nested ((/\))
import Uncurried.RWSE (RWSE, runRWSE)

withdraw :: Int -> RWSE Int String Int String Unit
withdraw amount = do
  minimum <- ask
  balance <- get
  let remaining = balance - amount
  if remaining < minimum then throwError "below reserve" else tell "approved;"
  put remaining
  tell "debited"

run :: Int -> Int -> Int -> { balance :: Int, status :: String, log :: String }
run minimum initial amount = case runRWSE minimum initial (withdraw amount) of
  balance /\ result /\ log -> { balance, status: either identity (const "ok") result, log }
