package
{
   import Game.Manager.Effect.Hit.ClipAnim;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4335")]
   public dynamic class hit_slash_mc extends ClipAnim
   {
      
      public function hit_slash_mc()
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

