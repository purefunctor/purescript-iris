module Main where

import Prelude

import Data.Either (Either(..))
import Data.String.Regex as Regex
import Effect (Effect)
import Effect.Console (log)

main :: Effect Unit
main = do
  case Regex.regex "" (Regex.parseFlags "gu") of
    Left message -> log message
    Right regex -> do
      log (show regex <> Regex.replace regex "|" "😀x")
      log (show (Regex.match regex "😀x") <> show (Regex.split regex "😀x"))
  case Regex.regex "a" (Regex.parseFlags "y") of
    Left message -> log message
    Right regex -> do
      log (Regex.replace regex "1" "aa")
      log (show (Regex.test regex "aa") <> show (Regex.search regex "aa"))
      log (Regex.replace regex "2" "aa")
      log (show (Regex.split regex "baab"))
