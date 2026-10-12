package Game
{
   public class Main
   {
      
      private var mGF:* = null;
      
      public function Main()
      {
         super();
      }
      
      public function init(param1:*) : *
      {
         this.mGF = new GameFramework();
         this.mGF.initialise(param1);
      }
      
      public function startPreloader() : *
      {
         var _loc1_:* = new preloader_mc();
         _loc1_.init(this.mGF);
      }
      
      public function startGame() : *
      {
         var _loc1_:* = undefined;
         var _loc2_:* = undefined;
         if(this.mGF.hostMgr._block_site)
         {
            _loc1_ = new warning_mc();
            _loc1_.init(this.mGF);
         }
         else
         {
            _loc2_ = new intro_splash_mc();
            _loc2_.init(this.mGF);
         }
      }
   }
}

