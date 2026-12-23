module Main where

import Prelude

import Data.Either (Either(..), isLeft)
import Data.String.Regex as Regex
import Effect (Effect)
import Effect.Console (log)

main :: Effect Unit
main = do
  log (show (isLeft (Regex.regex "(" mempty)))
  case Regex.regex "(?<word>\\p{L}+)/(\\d+)?" (Regex.parseFlags "iu") of
    Left message -> log message
    Right regex -> do
      let input = "😀É/!"
      log (show regex <> Regex.source regex <> Regex.renderFlags (Regex.flags regex))
      log (show (Regex.search regex input) <> show (Regex.match regex input))
      log (Regex.replace regex "$$ $` $& $' $<word> $2 $01 $10" input)
      log (Regex.replace' regex (\whole groups -> whole <> show groups) input)
      log (show (Regex.split regex "!abc/12?"))
