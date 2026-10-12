package
{
   import Game.Manager.Effect.Hit.ClipAnim;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4250")]
   public dynamic class hit_fatal_mc extends ClipAnim
   {
      
      public function hit_fatal_mc()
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

