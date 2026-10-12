package
{
   import Game.Manager.Effect.Hit.ClipAnim;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4349")]
   public dynamic class hit_strike_mc extends ClipAnim
   {
      
      public function hit_strike_mc()
      {
         super();
         addFrameScript(10,this.frame11);
      }
      
      internal function frame11() : *
      {
         stop();
      }
   }
}

