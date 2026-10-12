package Game.System.GameObject.Spell
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class SpellFirstAid extends MovieClip
   {
      
      private var mGF:* = null;
      
      private var bSys:* = null;
      
      private var dispCont:* = null;
      
      private var _is_paused:Boolean = false;
      
      private var mHero:*;
      
      public function SpellFirstAid()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
         trace("heal destroy !!=");
      }
      
      public function init(param1:*, param2:int = 0, param3:int = 0, param4:Number = 1, param5:int = 0) : *
      {
         var _loc7_:* = undefined;
         var _loc8_:* = undefined;
         this.mGF = param1;
         this.dispCont = this.mGF.contEFFECT;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = param2;
         this.y = param3;
         this.scaleX = this.scaleY = param4;
         this.gotoAndPlay(1);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
         var _loc6_:int = int(this.mGF.contUNIT.numChildren);
         _loc8_ = 0;
         while(_loc8_ < _loc6_)
         {
            _loc7_ = this.mGF.contUNIT.getChildAt(_loc8_);
            if(_loc7_.isKOED() == false && Boolean(_loc7_.isTypeAs("hero")))
            {
               this.mHero = _loc7_;
               break;
            }
            _loc8_++;
         }
      }
      
      public function isPaused() : Boolean
      {
         if(this.mGF.isPaused)
         {
            if(this._is_paused == false)
            {
               this._is_paused = true;
               this.stop();
            }
         }
         else if(this._is_paused)
         {
            this._is_paused = false;
            this.play();
         }
         return this._is_paused;
      }
      
      private function update() : *
      {
         if(this.mHero == null)
         {
            this.destroy();
            return;
         }
         if(this.mHero)
         {
            if(this.currentFrame == 25)
            {
               if(this.mHero.isKOED() == false)
               {
                  this.mHero.setDamageHeal(this.mHero.getLifeMax() * 0.6);
                  this.mGF.soundMgr.playSoundEffect("hit_heal",0.3);
               }
            }
            this.x = this.mHero.x;
            this.y = this.mHero.y;
         }
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(this.isPaused() == false)
         {
            this.update();
         }
         if(this.currentFrame >= this.totalFrames)
         {
            this.destroy();
         }
      }
   }
}

