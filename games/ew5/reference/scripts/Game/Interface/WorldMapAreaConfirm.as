package Game.Interface
{
   import flash.events.MouseEvent;
   
   public class WorldMapAreaConfirm
   {
      
      private var mGF:*;
      
      private var dispCont:*;
      
      private var clip:*;
      
      private var _title:String = "";
      
      private var _desc:String = "";
      
      private var _target:String = "";
      
      private var _confirm_ok:Boolean = false;
      
      private var _dx:int = 0;
      
      private var _dy:int = 0;
      
      public function WorldMapAreaConfirm(param1:*, param2:String = "", param3:String = "")
      {
         super();
         this.mGF = param1;
         this.dispCont = this.mGF.contMENU2;
         this._title = param2;
         this._desc = param3;
         this._target = "";
         this._confirm_ok = false;
      }
      
      public function destroy() : *
      {
         this.removeDialog();
         this.dispCont = null;
         this.mGF = null;
      }
      
      public function showDialog() : *
      {
         this.removeDialog();
         if(this.clip == null)
         {
            this.clip = new worldmap_area_confirm_mc();
            this.dispCont.addChild(this.clip);
            this.clip.x = 0;
            this.clip.y = 0;
            this.clip.title.htmlText = this._title;
            this.clip.desc.htmlText = this._desc;
            this._confirm_ok = false;
            this.clip.btn_yes.addEventListener(MouseEvent.CLICK,this.battleYesClick,false,0,true);
            this.clip.btn_no.addEventListener(MouseEvent.CLICK,this.battleNoClick,false,0,true);
         }
      }
      
      public function removeDialog() : *
      {
         if(this.clip)
         {
            this.clip.btn_yes.removeEventListener(MouseEvent.CLICK,this.battleYesClick);
            this.clip.btn_no.removeEventListener(MouseEvent.CLICK,this.battleNoClick);
            this.dispCont.removeChild(this.clip);
            this.clip = null;
         }
      }
      
      public function setTitle(param1:String = "") : *
      {
         this._title = param1;
         this.clip.title.htmlText = this._title;
      }
      
      public function setDesc(param1:String = "") : *
      {
         this._desc = param1;
         this.clip.desc.htmlText = this._desc;
      }
      
      public function setTarget(param1:String = "") : *
      {
         this._target = param1;
         this.clip.target.htmlText = this._target;
      }
      
      public function isOk() : Boolean
      {
         if(this._confirm_ok)
         {
            this._confirm_ok = false;
            return true;
         }
         return false;
      }
      
      private function battleYesClick(param1:MouseEvent) : void
      {
         this._confirm_ok = true;
         this.removeDialog();
      }
      
      private function battleNoClick(param1:MouseEvent) : void
      {
         this._confirm_ok = false;
         this.removeDialog();
      }
   }
}

